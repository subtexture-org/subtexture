//! Catalog of Subtexture services and bounded `<500 ms` concurrent health probes.

use crate::config::GlobalConfig;
use serde::Serialize;
use std::time::{Duration, Instant};
use tokio::net::TcpStream;

/// Hard upper bound on any `/health` HTTP probe so `subtexture status` never
/// stalls or piles slow requests onto a busy daemon.
pub const HEALTH_PROBE_TIMEOUT: Duration = Duration::from_millis(500);

/// Fast TCP fallback probe when an HTTP health route is auth-gated, legacy, or slow.
pub const TCP_PROBE_TIMEOUT: Duration = Duration::from_millis(120);

/// Static descriptor for a Subtexture daemon or service.
#[derive(Clone, Copy, Debug)]
pub struct ServiceSpec {
    pub slug: &'static str,
    pub display_name: &'static str,
    pub repo_name: &'static str,
    pub cli_bin: &'static str,
    pub daemon_bin: &'static str,
    pub start_args: &'static [&'static str],
    pub health_paths: &'static [&'static str],
    pub managed_by_up: bool,
    pub rust_installable: bool,
}

pub const SERVICE_CATALOG: &[ServiceSpec] = &[
    ServiceSpec {
        slug: "gitlex",
        display_name: "git-lex",
        repo_name: "git-lex",
        cli_bin: "git-lex",
        daemon_bin: "gitlexd",
        start_args: &[],
        health_paths: &["/gitlex/health", "/git-lex/health", "/health"],
        managed_by_up: true,
        rust_installable: true,
    },
    ServiceSpec {
        slug: "ravel",
        display_name: "ravel",
        repo_name: "ravel",
        cli_bin: "ravel",
        daemon_bin: "raveld",
        start_args: &[],
        health_paths: &["/ravel/health", "/health"],
        managed_by_up: true,
        rust_installable: true,
    },
    ServiceSpec {
        slug: "pan",
        display_name: "pan",
        repo_name: "pan",
        cli_bin: "pan",
        daemon_bin: "pand",
        start_args: &[],
        health_paths: &["/pan/health", "/health"],
        managed_by_up: true,
        rust_installable: true,
    },
    ServiceSpec {
        slug: "horae",
        display_name: "horae",
        repo_name: "horae",
        cli_bin: "horae",
        daemon_bin: "horaed",
        start_args: &[],
        health_paths: &["/horae/health", "/health"],
        managed_by_up: true,
        rust_installable: true,
    },
    ServiceSpec {
        slug: "syrinx",
        display_name: "syrinx",
        repo_name: "syrinx",
        cli_bin: "syrinx",
        daemon_bin: "syrinx",
        start_args: &["serve"],
        health_paths: &["/syrinx/health"],
        managed_by_up: true,
        rust_installable: true,
    },
    ServiceSpec {
        slug: "punctum",
        display_name: "punctum",
        repo_name: "punctum",
        cli_bin: "punctum",
        daemon_bin: "punctumd",
        start_args: &[],
        health_paths: &["/punctum/health", "/health"],
        managed_by_up: true,
        rust_installable: true,
    },
    ServiceSpec {
        slug: "iris",
        display_name: "iris",
        repo_name: "iris",
        cli_bin: "iris",
        daemon_bin: "iris",
        start_args: &["daemon", "run"],
        health_paths: &["/iris/health", "/health"],
        managed_by_up: true,
        rust_installable: false,
    },
    ServiceSpec {
        slug: "arke",
        display_name: "arke",
        repo_name: "arke",
        cli_bin: "arke",
        daemon_bin: "arke",
        start_args: &["daemon", "run"],
        health_paths: &["/arke/health", "/health"],
        managed_by_up: true,
        rust_installable: false,
    },
    ServiceSpec {
        slug: "subtexture-ui",
        display_name: "subtexture-ui",
        repo_name: "subtexture-ui",
        cli_bin: "subtexture-ui",
        daemon_bin: "subtexture-ui",
        start_args: &["--no-open"],
        health_paths: &["/api/health", "/api/sections", "/"],
        managed_by_up: true,
        rust_installable: true,
    },
    ServiceSpec {
        slug: "copia",
        display_name: "copia",
        repo_name: "copia",
        cli_bin: "cosee",
        daemon_bin: "copia-app",
        start_args: &["--no-open"],
        health_paths: &["/copia/health", "/health"],
        managed_by_up: true,
        rust_installable: true,
    },
];

/// Look up a `ServiceSpec` by slug or alias (`git-lex` -> `gitlex`).
pub fn find_service(name: &str) -> Option<&'static ServiceSpec> {
    let key = match name {
        "git-lex" => "gitlex",
        other => other,
    };
    SERVICE_CATALOG.iter().find(|s| s.slug == key)
}

/// Runtime health classification for a service.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ProbeState {
    Healthy,
    AuthGated,
    ListeningNoFastHealth,
    Stopped,
}

impl ProbeState {
    pub fn is_running(self) -> bool {
        !matches!(self, Self::Stopped)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Healthy => "healthy",
            Self::AuthGated => "listening (auth-gated)",
            Self::ListeningNoFastHealth => "listening (health >500ms or legacy route)",
            Self::Stopped => "stopped",
        }
    }
}

/// Structured probe report for one service.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ServiceStatus {
    pub slug: &'static str,
    pub display_name: &'static str,
    pub host: String,
    pub port: u16,
    pub state: ProbeState,
    pub latency_ms: Option<u64>,
    pub health_path: Option<String>,
    pub version: Option<String>,
    pub auth_mode: Option<String>,
    pub completed_last2h: Option<u64>,
    pub failed_last2h: Option<u64>,
    pub has_last2h: bool,
}

/// Probe all services in `SERVICE_CATALOG` concurrently within `<500 ms`.
pub async fn probe_all_services(cfg: &GlobalConfig) -> Vec<ServiceStatus> {
    let client = reqwest::Client::builder()
        .timeout(HEALTH_PROBE_TIMEOUT)
        .build()
        .expect("reqwest client build");

    let mut tasks = Vec::with_capacity(SERVICE_CATALOG.len());
    for spec in SERVICE_CATALOG {
        let client = client.clone();
        let host = cfg.bind_host.clone();
        let port = cfg.ports.port_for(spec.slug).unwrap_or(0);
        tasks.push(tokio::spawn(async move {
            probe_one(&client, spec, &host, port).await
        }));
    }

    let mut out = Vec::with_capacity(tasks.len());
    for t in tasks {
        if let Ok(res) = t.await {
            out.push(res);
        }
    }
    out
}

/// Probe a single service on `host:port`.
pub async fn probe_one(
    client: &reqwest::Client,
    spec: &'static ServiceSpec,
    host: &str,
    port: u16,
) -> ServiceStatus {
    // Fast TCP pre-check avoids waiting 500 ms on stopped ports and tells us
    // immediately whether a process is bound to `host:port`.
    let addr = format!("{host}:{port}");
    let tcp_up = tokio::time::timeout(TCP_PROBE_TIMEOUT, TcpStream::connect(&addr))
        .await
        .map(|r| r.is_ok())
        .unwrap_or(false);

    if !tcp_up {
        return ServiceStatus {
            slug: spec.slug,
            display_name: spec.display_name,
            host: host.to_string(),
            port,
            state: ProbeState::Stopped,
            latency_ms: None,
            health_path: None,
            version: None,
            auth_mode: None,
            completed_last2h: None,
            failed_last2h: None,
            has_last2h: false,
        };
    }

    let mut saw_auth_gate = false;
    for path in spec.health_paths {
        let url = format!("http://{host}:{port}{path}");
        let started = Instant::now();
        match client.get(&url).send().await {
            Ok(resp) => {
                let elapsed = started.elapsed().as_millis() as u64;
                let code = resp.status().as_u16();
                if (200..300).contains(&code) {
                    let json = resp.json::<serde_json::Value>().await.ok();
                    let version = json
                        .as_ref()
                        .and_then(|v| v.get("version"))
                        .and_then(|v| v.as_str())
                        .map(str::to_string);
                    let auth_mode = json
                        .as_ref()
                        .and_then(|v| {
                            v.get("authMode")
                                .or_else(|| v.get("auth_mode"))
                                .or_else(|| v.pointer("/identity/authMode"))
                                .or_else(|| v.pointer("/identity/auth_mode"))
                        })
                        .and_then(|v| v.as_str())
                        .map(str::to_string);
                    let last2h = json.as_ref().and_then(|v| v.get("last2h"));
                    let completed_last2h = last2h
                        .and_then(|l| {
                            l.get("processed")
                                .or_else(|| l.get("completed"))
                                .or_else(|| l.get("succeeded"))
                        })
                        .and_then(|v| v.as_u64());
                    let failed_last2h = last2h
                        .and_then(|l| l.get("failed"))
                        .and_then(|v| v.as_u64());
                    return ServiceStatus {
                        slug: spec.slug,
                        display_name: spec.display_name,
                        host: host.to_string(),
                        port,
                        state: ProbeState::Healthy,
                        latency_ms: Some(elapsed),
                        health_path: Some((*path).to_string()),
                        version,
                        auth_mode,
                        completed_last2h,
                        failed_last2h,
                        has_last2h: last2h.is_some(),
                    };
                } else if code == 401 || code == 403 {
                    saw_auth_gate = true;
                }
            }
            Err(_) => {
                // Timeout or connection reset on this path; stop probing slower
                // fallbacks on the same daemon so we never stack slow requests.
                break;
            }
        }
    }

    ServiceStatus {
        slug: spec.slug,
        display_name: spec.display_name,
        host: host.to_string(),
        port,
        state: if saw_auth_gate {
            ProbeState::AuthGated
        } else {
            ProbeState::ListeningNoFastHealth
        },
        latency_ms: None,
        health_path: None,
        version: None,
        auth_mode: None,
        completed_last2h: None,
        failed_last2h: None,
        has_last2h: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{routing::get, Json, Router};

    #[tokio::test]
    async fn probe_one_parses_standard_health_and_last2h() {
        let app = Router::new().route(
            "/punctum/health",
            get(|| async {
                Json(serde_json::json!({
                    "version": "0.2.0",
                    "authMode": "enforced",
                    "last2h": {
                        "bucketSeconds": 300,
                        "processed": 42,
                        "failed": 1
                    }
                }))
            }),
        );
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        tokio::spawn(async move {
            axum::serve(listener, app).await.unwrap();
        });

        let client = reqwest::Client::builder()
            .timeout(HEALTH_PROBE_TIMEOUT)
            .build()
            .unwrap();
        let spec = find_service("punctum").unwrap();
        let status = probe_one(&client, spec, "127.0.0.1", port).await;
        assert_eq!(status.state, ProbeState::Healthy);
        assert_eq!(status.version.as_deref(), Some("0.2.0"));
        assert_eq!(status.auth_mode.as_deref(), Some("enforced"));
        assert!(status.has_last2h);
        assert_eq!(status.completed_last2h, Some(42));
        assert_eq!(status.failed_last2h, Some(1));
    }

    #[tokio::test]
    async fn probe_one_reports_stopped_quickly_on_unused_port() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        drop(listener);

        let client = reqwest::Client::builder()
            .timeout(HEALTH_PROBE_TIMEOUT)
            .build()
            .unwrap();
        let spec = find_service("ravel").unwrap();
        let status = probe_one(&client, spec, "127.0.0.1", port).await;
        assert_eq!(status.state, ProbeState::Stopped);
    }
}
