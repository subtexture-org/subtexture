//! Non-destructive local daemon lifecycle management (`subtexture up` / `down`).
//!
//! Safety invariants:
//! - `up` probes `host:port` first and NEVER restarts or disturbs a daemon that
//!   is already listening on its configured port.
//! - `down` terminates only daemons whose PID is recorded in Subtexture's own
//!   `~/.local/state/subtexture/run/<daemon>.pid` file.

use crate::config::GlobalConfig;
use crate::services::{
    find_service, probe_one, ServiceSpec, HEALTH_PROBE_TIMEOUT, SERVICE_CATALOG, TCP_PROBE_TIMEOUT,
};
use anyhow::{Context, Result};
use serde::Serialize;
use std::fs::{self, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use tessera::paths::SubtexturePaths;
use tokio::net::TcpStream;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LifecycleAction {
    pub slug: &'static str,
    pub daemon_bin: &'static str,
    pub port: u16,
    pub outcome: String,
    pub pid: Option<u32>,
    pub log_file: Option<PathBuf>,
}

/// Locate an executable by name in `PATH`, falling back to `~/.cargo/bin/<bin>`.
pub fn resolve_binary(paths: &SubtexturePaths, bin_name: &str) -> Option<PathBuf> {
    if let Some(path_var) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let candidate = dir.join(bin_name);
            if is_executable_file(&candidate) {
                return Some(candidate);
            }
        }
    }
    let cargo_bin = paths.home_dir().join(".cargo/bin").join(bin_name);
    if is_executable_file(&cargo_bin) {
        return Some(cargo_bin);
    }
    let local_bin = paths.home_dir().join(".local/bin").join(bin_name);
    if is_executable_file(&local_bin) {
        return Some(local_bin);
    }
    None
}

fn is_executable_file(path: &Path) -> bool {
    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    if !meta.is_file() {
        return false;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        meta.permissions().mode() & 0o111 != 0
    }
    #[cfg(not(unix))]
    {
        true
    }
}

fn select_targets(only: &[String]) -> Result<Vec<&'static ServiceSpec>> {
    if only.is_empty() {
        return Ok(SERVICE_CATALOG
            .iter()
            .filter(|s| s.managed_by_up)
            .collect());
    }
    let mut out = Vec::with_capacity(only.len());
    for name in only {
        let spec = find_service(name)
            .with_context(|| format!("unknown Subtexture service '{}'", name))?;
        out.push(spec);
    }
    Ok(out)
}

/// Start all managed (or `--only` selected) Subtexture daemons that are not yet running.
pub async fn bring_up(
    paths: &SubtexturePaths,
    cfg: &GlobalConfig,
    only: &[String],
) -> Result<Vec<LifecycleAction>> {
    let targets = select_targets(only)?;
    fs::create_dir_all(paths.run_dir())?;
    fs::create_dir_all(paths.logs_dir())?;

    let client = reqwest::Client::builder()
        .timeout(HEALTH_PROBE_TIMEOUT)
        .build()?;

    let mut results = Vec::with_capacity(targets.len());
    for spec in targets {
        let port = cfg.ports.port_for(spec.slug).unwrap_or(0);
        let live = probe_one(&client, spec, &cfg.bind_host, port).await;
        if live.state.is_running() {
            results.push(LifecycleAction {
                slug: spec.slug,
                daemon_bin: spec.daemon_bin,
                port,
                outcome: "already-running".to_string(),
                pid: read_pid(&paths.pid_file(spec.daemon_bin)),
                log_file: None,
            });
            continue;
        }

        let Some(bin_path) = resolve_binary(paths, spec.daemon_bin) else {
            results.push(LifecycleAction {
                slug: spec.slug,
                daemon_bin: spec.daemon_bin,
                port,
                outcome: "not-installed".to_string(),
                pid: None,
                log_file: None,
            });
            continue;
        };

        let log_path = paths.log_file(spec.daemon_bin);
        let log_out = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&log_path)
            .with_context(|| format!("failed opening log {}", log_path.display()))?;
        let log_err = log_out.try_clone()?;

        let mut cmd = Command::new(&bin_path);
        cmd.args(spec.start_args)
            .stdin(Stdio::null())
            .stdout(Stdio::from(log_out))
            .stderr(Stdio::from(log_err));
        if spec.slug == "subtexture-ui" {
            if let Some(judge) = resolve_punctum_judge(cfg, paths) {
                cmd.args(["--punctum-judge", &judge]);
            }
        }

        let child = cmd
            .spawn()
            .with_context(|| format!("failed spawning {}", bin_path.display()))?;
        let pid = child.id();
        let pid_path = paths.pid_file(spec.daemon_bin);
        fs::write(&pid_path, format!("{pid}\n"))?;

        let ready = wait_for_tcp(&cfg.bind_host, port, Duration::from_secs(3)).await;
        results.push(LifecycleAction {
            slug: spec.slug,
            daemon_bin: spec.daemon_bin,
            port,
            outcome: if ready {
                "started".to_string()
            } else {
                "spawned-awaiting-bind".to_string()
            },
            pid: Some(pid),
            log_file: Some(log_path),
        });
    }

    Ok(results)
}

/// Stop managed (or `--only` selected) Subtexture daemons tracked by Subtexture pidfiles.
pub async fn bring_down(
    paths: &SubtexturePaths,
    cfg: &GlobalConfig,
    only: &[String],
) -> Result<Vec<LifecycleAction>> {
    let mut targets = select_targets(only)?;
    targets.reverse();

    let mut results = Vec::with_capacity(targets.len());
    for spec in targets {
        let port = cfg.ports.port_for(spec.slug).unwrap_or(0);
        let pid_path = paths.pid_file(spec.daemon_bin);
        let Some(pid) = read_pid(&pid_path) else {
            results.push(LifecycleAction {
                slug: spec.slug,
                daemon_bin: spec.daemon_bin,
                port,
                outcome: "no-pidfile".to_string(),
                pid: None,
                log_file: None,
            });
            continue;
        };

        let outcome = terminate_pid(pid);
        let _ = fs::remove_file(&pid_path);
        results.push(LifecycleAction {
            slug: spec.slug,
            daemon_bin: spec.daemon_bin,
            port,
            outcome,
            pid: Some(pid),
            log_file: None,
        });
    }
    Ok(results)
}

fn read_pid(pid_path: &Path) -> Option<u32> {
    let raw = fs::read_to_string(pid_path).ok()?;
    raw.trim().parse::<u32>().ok().filter(|p| *p > 1)
}

async fn wait_for_tcp(host: &str, port: u16, max_wait: Duration) -> bool {
    let addr = format!("{host}:{port}");
    let deadline = Instant::now() + max_wait;
    while Instant::now() < deadline {
        if tokio::time::timeout(TCP_PROBE_TIMEOUT, TcpStream::connect(&addr))
            .await
            .map(|r| r.is_ok())
            .unwrap_or(false)
        {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(120)).await;
    }
    false
}

fn terminate_pid(pid: u32) -> String {
    #[cfg(unix)]
    {
        let status = Command::new("kill")
            .args(["-TERM", &pid.to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        match status {
            Ok(s) if s.success() => "stopped".to_string(),
            _ => "stale-pid".to_string(),
        }
    }
    #[cfg(not(unix))]
    {
        let _ = pid;
        "unsupported-platform".to_string()
    }
}

/// Resolve `org/store` for `subtexture-ui --punctum-judge` from explicit config
/// or from `identity/owner.json`'s owner IRI (`https://<host>/<org>/<store>/...`).
fn resolve_punctum_judge(cfg: &GlobalConfig, paths: &SubtexturePaths) -> Option<String> {
    if let Some(j) = cfg
        .punctum_judge
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return Some(j.to_string());
    }
    let owner_path = paths.identity_dir().join("owner.json");
    let raw = fs::read_to_string(owner_path).ok()?;
    let val: serde_json::Value = serde_json::from_str(&raw).ok()?;
    let iri = val.get("owner")?.as_str()?;
    parse_org_store_from_iri(iri)
}

fn parse_org_store_from_iri(iri: &str) -> Option<String> {
    let rest = iri
        .strip_prefix("https://")
        .or_else(|| iri.strip_prefix("http://"))?;
    let mut parts = rest.split('/').filter(|s| !s.is_empty());
    let _host = parts.next()?;
    let org = parts.next()?;
    let store = parts.next()?;
    Some(format!("{org}/{store}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_org_store_from_owner_iri() {
        assert_eq!(
            parse_org_store_from_iri("https://subtexture.org/acme/alice/soul/Soul/alice"),
            Some("acme/alice".to_string())
        );
        assert_eq!(parse_org_store_from_iri("not-a-url"), None);
    }
}
