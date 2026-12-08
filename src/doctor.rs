//! Host diagnostics (`subtexture doctor`): verifies toolchain, configuration
//! syntax, restricted directory permissions, store paths, binaries, and fast
//! `<500 ms` daemon health responses.

use crate::config::{validate_auth_mode, GlobalConfig};
use crate::registry::StoresRegistry;
use crate::services::{probe_all_services, ProbeState, SERVICE_CATALOG};
use crate::supervisor::resolve_binary;
use serde::Serialize;
use std::fs;
use tessera::paths::SubtexturePaths;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum CheckLevel {
    Ok,
    Warn,
    Fail,
}

impl CheckLevel {
    pub fn tag(self) -> &'static str {
        match self {
            Self::Ok => "OK  ",
            Self::Warn => "WARN",
            Self::Fail => "FAIL",
        }
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DoctorCheck {
    pub category: &'static str,
    pub name: String,
    pub level: CheckLevel,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DoctorReport {
    pub ok_count: usize,
    pub warn_count: usize,
    pub fail_count: usize,
    pub checks: Vec<DoctorCheck>,
}

pub async fn run_doctor(paths: &SubtexturePaths) -> DoctorReport {
    let mut checks = Vec::new();

    // 1. Toolchain binaries
    for tool in ["git", "cargo", "rustc"] {
        match resolve_binary(paths, tool) {
            Some(p) => checks.push(DoctorCheck {
                category: "toolchain",
                name: tool.to_string(),
                level: CheckLevel::Ok,
                detail: p.display().to_string(),
            }),
            None => checks.push(DoctorCheck {
                category: "toolchain",
                name: tool.to_string(),
                level: CheckLevel::Warn,
                detail: "not found in PATH".to_string(),
            }),
        }
    }

    // 2. Configuration & permissions
    let cfg_path = paths.global_config_file();
    let cfg = if cfg_path.exists() {
        match GlobalConfig::load_from_file(&cfg_path) {
            Ok(c) => {
                let auth_ok = validate_auth_mode(&c.auth_mode).is_ok();
                checks.push(DoctorCheck {
                    category: "config",
                    name: "config.toml".to_string(),
                    level: if auth_ok {
                        CheckLevel::Ok
                    } else {
                        CheckLevel::Fail
                    },
                    detail: format!(
                        "{} (auth_mode = {})",
                        cfg_path.display(),
                        c.auth_mode
                    ),
                });
                c
            }
            Err(e) => {
                checks.push(DoctorCheck {
                    category: "config",
                    name: "config.toml".to_string(),
                    level: CheckLevel::Fail,
                    detail: e.to_string(),
                });
                GlobalConfig::default()
            }
        }
    } else {
        checks.push(DoctorCheck {
            category: "config",
            name: "config.toml".to_string(),
            level: CheckLevel::Warn,
            detail: format!(
                "{} not initialized yet (run `subtexture init`)",
                cfg_path.display()
            ),
        });
        GlobalConfig::default()
    };

    let secrets_dir = paths.secrets_dir();
    if secrets_dir.exists() {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            match fs::metadata(&secrets_dir) {
                Ok(m) => {
                    let mode = m.permissions().mode() & 0o777;
                    let ok = mode & 0o077 == 0;
                    checks.push(DoctorCheck {
                        category: "security",
                        name: "secrets-dir-mode".to_string(),
                        level: if ok {
                            CheckLevel::Ok
                        } else {
                            CheckLevel::Fail
                        },
                        detail: format!("{} (mode {:04o})", secrets_dir.display(), mode),
                    });
                }
                Err(e) => checks.push(DoctorCheck {
                    category: "security",
                    name: "secrets-dir-mode".to_string(),
                    level: CheckLevel::Fail,
                    detail: e.to_string(),
                }),
            }
        }
    }

    let jwks = paths.jwks_file();
    checks.push(DoctorCheck {
        category: "security",
        name: "identity-keyring".to_string(),
        level: if jwks.is_file() {
            CheckLevel::Ok
        } else {
            CheckLevel::Warn
        },
        detail: if jwks.is_file() {
            format!("jwks.json present at {}", jwks.display())
        } else {
            format!("no jwks.json at {}", jwks.display())
        },
    });

    // 3. Store registry
    let stores_path = paths.stores_registry_file();
    if stores_path.exists() {
        match StoresRegistry::load_from_file(&stores_path) {
            Ok(reg) => {
                let missing: Vec<_> = reg
                    .stores
                    .iter()
                    .filter(|s| !s.path.is_dir())
                    .map(|s| s.path.display().to_string())
                    .collect();
                if missing.is_empty() {
                    checks.push(DoctorCheck {
                        category: "stores",
                        name: "stores.toml".to_string(),
                        level: CheckLevel::Ok,
                        detail: format!(
                            "{} registered store(s), all directories present",
                            reg.stores.len()
                        ),
                    });
                } else {
                    checks.push(DoctorCheck {
                        category: "stores",
                        name: "stores.toml".to_string(),
                        level: CheckLevel::Warn,
                        detail: format!(
                            "{} missing store folder(s): {}",
                            missing.len(),
                            missing.join(", ")
                        ),
                    });
                }
            }
            Err(e) => checks.push(DoctorCheck {
                category: "stores",
                name: "stores.toml".to_string(),
                level: CheckLevel::Fail,
                detail: e.to_string(),
            }),
        }
    } else {
        checks.push(DoctorCheck {
            category: "stores",
            name: "stores.toml".to_string(),
            level: CheckLevel::Warn,
            detail: format!("{} not created yet", stores_path.display()),
        });
    }

    // 4. Component binaries
    for spec in SERVICE_CATALOG {
        let cli_found = resolve_binary(paths, spec.cli_bin);
        let daemon_found = resolve_binary(paths, spec.daemon_bin);
        match (cli_found, daemon_found) {
            (Some(_), Some(d)) => checks.push(DoctorCheck {
                category: "binaries",
                name: spec.display_name.to_string(),
                level: CheckLevel::Ok,
                detail: format!(
                    "{} + {} ({})",
                    spec.cli_bin,
                    spec.daemon_bin,
                    d.display()
                ),
            }),
            (Some(c), None) => checks.push(DoctorCheck {
                category: "binaries",
                name: spec.display_name.to_string(),
                level: CheckLevel::Warn,
                detail: format!(
                    "{} found ({}), daemon {} missing",
                    spec.cli_bin,
                    c.display(),
                    spec.daemon_bin
                ),
            }),
            (None, Some(d)) => checks.push(DoctorCheck {
                category: "binaries",
                name: spec.display_name.to_string(),
                level: CheckLevel::Ok,
                detail: format!("daemon {} ({})", spec.daemon_bin, d.display()),
            }),
            (None, None) => checks.push(DoctorCheck {
                category: "binaries",
                name: spec.display_name.to_string(),
                level: CheckLevel::Warn,
                detail: "not installed".to_string(),
            }),
        }
    }

    // 5. Live service health probes (<500 ms ceiling)
    for st in probe_all_services(&cfg).await {
        let (level, detail) = match st.state {
            ProbeState::Healthy => (
                CheckLevel::Ok,
                format!(
                    "healthy on :{} ({} ms, version={}, last2h={})",
                    st.port,
                    st.latency_ms.unwrap_or(0),
                    st.version.as_deref().unwrap_or("-"),
                    if st.has_last2h { "yes" } else { "no" }
                ),
            ),
            ProbeState::AuthGated => (
                CheckLevel::Ok,
                format!("listening on :{} (auth-gated)", st.port),
            ),
            ProbeState::ListeningNoFastHealth => (
                CheckLevel::Warn,
                format!(
                    "listening on :{}, but /{{service}}/health exceeded 500 ms or returned 404",
                    st.port
                ),
            ),
            ProbeState::Stopped => (
                CheckLevel::Warn,
                format!("not running on :{}", st.port),
            ),
        };
        checks.push(DoctorCheck {
            category: "services",
            name: st.display_name.to_string(),
            level,
            detail,
        });
    }

    let ok_count = checks.iter().filter(|c| c.level == CheckLevel::Ok).count();
    let warn_count = checks
        .iter()
        .filter(|c| c.level == CheckLevel::Warn)
        .count();
    let fail_count = checks
        .iter()
        .filter(|c| c.level == CheckLevel::Fail)
        .count();

    DoctorReport {
        ok_count,
        warn_count,
        fail_count,
        checks,
    }
}
