//! Authentication and authorization operator workflows (`subtexture auth`):
//! - `status`: inspect resolved `AuthMode`, keyring files, active service grants, and live daemon modes
//! - `mode`: switch `config.toml` atomically between `permissive` and `enforced`
//! - `grant-defaults`: preview or apply the standard Section 10.2 service grants
//! - `verify`: run the isolated 12-invariant two-squad conformance suite and optional `--live` probes

use crate::config::GlobalConfig;
use crate::registry::StoresRegistry;
use crate::services::{
    probe_all_services, probe_one, ProbeState, ServiceSpec, HEALTH_PROBE_TIMEOUT, SERVICE_CATALOG,
};
use crate::supervisor::resolve_binary;
use anyhow::{Context, Result};
use axum::body::{to_bytes, Body};
use axum::extract::{Path as AxumPath, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, Request, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use ed25519_dalek::{Signer, SigningKey};
use serde::Serialize;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};
use tessera::paths::SubtexturePaths;
use tessera::{
    check_machine_owner, check_store_read, check_store_write, permitted_graphs,
    www_authenticate_invalid_token, AuthMode, Denial, Grants, GraphDescriptor, Jwks, Keyring,
    Owner, StoreIdentity, Visibility, AUDIENCE, GRANT_TYP,
};
use tower::Service as _;

/// Standard Section 10.2 service grant definition.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub struct DefaultServiceGrant {
    pub service: &'static str,
    pub scope: &'static str,
}

/// Canonical Section 10.2 default service grants for Subtexture host apps and daemons.
pub const DEFAULT_SERVICE_GRANTS: &[DefaultServiceGrant] = &[
    DefaultServiceGrant {
        service: "subtexture-ui",
        scope: "git-lex:read ravel:read pan:read pan:write syrinx:read horae:read punctum:read punctum:write iris:read arke:read",
    },
    DefaultServiceGrant {
        service: "punctum-ui",
        scope: "punctum:read punctum:write pan:read",
    },
    DefaultServiceGrant {
        service: "copia",
        scope: "git-lex:read ravel:read pan:read syrinx:read horae:read",
    },
    DefaultServiceGrant {
        service: "punctumd",
        scope: "pan:read iris:use",
    },
    DefaultServiceGrant {
        service: "horaed",
        scope: "pan:read pan:write iris:use arke:use",
    },
    DefaultServiceGrant {
        service: "pand",
        scope: "iris:use",
    },
    DefaultServiceGrant {
        service: "raveld",
        scope: "iris:use",
    },
    DefaultServiceGrant {
        service: "iris",
        scope: "arke:use",
    },
];

fn now_unix_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Active grant summary reported by `subtexture auth status`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ActiveGrantSummary {
    pub service: String,
    pub grantor: String,
    pub scope: String,
    pub jti: String,
    pub exp: u64,
    pub days_remaining: u64,
}

/// Live daemon authorization mode snapshot reported by `subtexture auth status`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DaemonAuthStatus {
    pub slug: &'static str,
    pub display_name: &'static str,
    pub port: u16,
    pub state: ProbeState,
    pub reported_auth_mode: Option<String>,
    pub matches_resolved_mode: Option<bool>,
}

/// Full report produced by `subtexture auth status`.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthStatusReport {
    pub auth_mode: String,
    pub config_auth_mode: String,
    pub env_override: Option<String>,
    pub overridden_by_env: bool,
    pub config_file: PathBuf,
    pub config_file_exists: bool,
    pub identity_dir: PathBuf,
    pub owner_file: PathBuf,
    pub owner_exists: bool,
    pub owner: Option<Owner>,
    pub jwks_file: PathBuf,
    pub jwks_exists: bool,
    pub jwks_key_count: usize,
    pub grants_file: PathBuf,
    pub grants_exists: bool,
    pub total_grant_records: usize,
    pub active_grants: Vec<ActiveGrantSummary>,
    pub daemons: Vec<DaemonAuthStatus>,
}

/// Collect `subtexture auth status` using process environment and live `/health` probes.
pub async fn run_auth_status(paths: &SubtexturePaths) -> Result<AuthStatusReport> {
    let env_raw = std::env::var("SUBTEXTURE_AUTH_MODE")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    collect_auth_status_with_env(paths, env_raw.as_deref()).await
}

/// Deterministic helper for `subtexture auth status` with an explicit `SUBTEXTURE_AUTH_MODE` input.
pub async fn collect_auth_status_with_env(
    paths: &SubtexturePaths,
    env_auth_mode: Option<&str>,
) -> Result<AuthStatusReport> {
    let config_file = paths.global_config_file();
    let config_file_exists = config_file.is_file();
    let config_mode = paths
        .auth_mode_from_file()
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;

    let (resolved_mode, env_override) = match env_auth_mode.map(str::trim).filter(|s| !s.is_empty())
    {
        Some(raw) => {
            let parsed = AuthMode::parse(raw)
                .map_err(|e| anyhow::anyhow!("SUBTEXTURE_AUTH_MODE: {e}"))?;
            (parsed, Some(parsed.as_str().to_string()))
        }
        None => (config_mode, None),
    };

    let identity_dir = paths.identity_dir();
    let jwks_file = identity_dir.join("jwks.json");
    let owner_file = identity_dir.join("owner.json");
    let grants_file = identity_dir.join("grants.json");

    let jwks_exists = jwks_file.is_file();
    let jwks_key_count = if jwks_exists {
        let raw = fs::read_to_string(&jwks_file)
            .with_context(|| format!("failed reading {}", jwks_file.display()))?;
        Jwks::from_json(&raw)
            .map_err(|e| anyhow::anyhow!("{}: {}", jwks_file.display(), e))?
            .len()
    } else {
        0
    };

    let owner_exists = owner_file.is_file();
    let owner = Owner::load_file(&owner_file).map_err(|e| anyhow::anyhow!(e.to_string()))?;

    let grants_exists = grants_file.is_file();
    let now = now_unix_secs();
    let (total_grant_records, active_grants) = if grants_exists {
        let raw = fs::read_to_string(&grants_file)
            .with_context(|| format!("failed reading {}", grants_file.display()))?;
        let parsed = Grants::from_json(&raw)
            .map_err(|e| anyhow::anyhow!("{}: {}", grants_file.display(), e))?;
        let total = parsed.grants.len();
        let active = parsed
            .grants
            .into_iter()
            .filter(|g| g.ended.is_none() && g.exp > now)
            .map(|g| ActiveGrantSummary {
                service: g.service,
                grantor: g.grantor,
                scope: g.scope,
                jti: g.jti,
                exp: g.exp,
                days_remaining: g.exp.saturating_sub(now) / 86_400,
            })
            .collect();
        (total, active)
    } else {
        (0, Vec::new())
    };

    let cfg = GlobalConfig::load_or_default(paths)?;
    let statuses = probe_all_services(&cfg).await;
    let daemons = statuses
        .into_iter()
        .map(|st| {
            let matches_resolved_mode = st
                .auth_mode
                .as_deref()
                .map(|m| m == resolved_mode.as_str());
            DaemonAuthStatus {
                slug: st.slug,
                display_name: st.display_name,
                port: st.port,
                state: st.state,
                reported_auth_mode: st.auth_mode,
                matches_resolved_mode,
            }
        })
        .collect();

    Ok(AuthStatusReport {
        auth_mode: resolved_mode.as_str().to_string(),
        config_auth_mode: config_mode.as_str().to_string(),
        overridden_by_env: env_override.is_some(),
        env_override,
        config_file,
        config_file_exists,
        identity_dir,
        owner_file,
        owner_exists,
        owner,
        jwks_file,
        jwks_exists,
        jwks_key_count,
        grants_file,
        grants_exists,
        total_grant_records,
        active_grants,
        daemons,
    })
}

/// Structured outcome returned by `subtexture auth mode <permissive|enforced>`.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthModeUpdateReport {
    pub previous_mode: String,
    pub auth_mode: String,
    pub changed: bool,
    pub config_file: PathBuf,
    pub env_override: Option<String>,
    pub guidance: Vec<String>,
}

/// Validate `requested_mode` via `tessera::AuthMode::parse`, persist atomically to
/// `paths.global_config_file()`, and build actionable next-step guidance.
pub fn set_auth_mode(paths: &SubtexturePaths, requested_mode: &str) -> Result<AuthModeUpdateReport> {
    let env_raw = std::env::var("SUBTEXTURE_AUTH_MODE")
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    set_auth_mode_with_env(paths, requested_mode, env_raw.as_deref())
}

pub fn set_auth_mode_with_env(
    paths: &SubtexturePaths,
    requested_mode: &str,
    env_auth_mode: Option<&str>,
) -> Result<AuthModeUpdateReport> {
    let parsed = AuthMode::parse(requested_mode).map_err(|e| anyhow::anyhow!(e.to_string()))?;
    let config_file = paths.global_config_file();
    let mut cfg = GlobalConfig::load_or_default(paths)?;
    let previous_mode = cfg.auth_mode.clone();
    let target_str = parsed.as_str().to_string();
    let changed = previous_mode != target_str || !config_file.exists();
    cfg.auth_mode = target_str.clone();
    cfg.save_atomic(&config_file)?;

    let mut guidance = Vec::new();
    if let Some(env_val) = env_auth_mode.map(str::trim).filter(|s| !s.is_empty()) {
        guidance.push(format!(
            "SUBTEXTURE_AUTH_MODE={env_val:?} is set in the current environment and overrides config.toml until unset."
        ));
    }

    let id_dir = paths.identity_dir();
    if parsed == AuthMode::Enforced {
        if !id_dir.join("jwks.json").is_file() {
            guidance.push(
                "No jwks.json found yet; bind at least one identity repository with `git lex identity bind`."
                    .to_string(),
            );
        }
        if !id_dir.join("owner.json").is_file() {
            guidance.push(
                "No owner.json found yet; record the machine owner from the owner repository with `git lex identity owner`."
                    .to_string(),
            );
        }
        guidance.push(
            "Issue or refresh standard service grants with `subtexture auth grant-defaults`."
                .to_string(),
        );
    }
    guidance.push(
        "Restart running daemons (`subtexture down && subtexture up`) so active processes reload auth_mode, then run `subtexture auth verify --live`."
            .to_string(),
    );

    Ok(AuthModeUpdateReport {
        previous_mode,
        auth_mode: target_str,
        changed,
        config_file,
        env_override: env_auth_mode.map(str::to_string),
        guidance,
    })
}

/// Per-service action item in `subtexture auth grant-defaults`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GrantPlanItem {
    pub service: String,
    pub scope: String,
    pub command: String,
    pub executed: bool,
    pub ok: bool,
}

/// Report returned by `subtexture auth grant-defaults [--dry-run]`.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GrantDefaultsReport {
    pub dry_run: bool,
    pub owner_present: bool,
    pub owner_repo: Option<PathBuf>,
    pub note: Option<String>,
    pub grants: Vec<GrantPlanItem>,
}

/// Apply or preview the 5 standard Section 10.2 service grants.
pub fn run_grant_defaults(paths: &SubtexturePaths, dry_run: bool) -> Result<GrantDefaultsReport> {
    run_grant_defaults_with_bin(paths, dry_run, None)
}

/// Testable implementation of `subtexture auth grant-defaults` with optional binary override.
pub fn run_grant_defaults_with_bin(
    paths: &SubtexturePaths,
    dry_run: bool,
    git_lex_override: Option<&Path>,
) -> Result<GrantDefaultsReport> {
    let owner_path = paths.identity_dir().join("owner.json");
    let owner = Owner::load_file(&owner_path).map_err(|e| anyhow::anyhow!(e.to_string()))?;

    let preview_items = || -> Vec<GrantPlanItem> {
        DEFAULT_SERVICE_GRANTS
            .iter()
            .map(|g| GrantPlanItem {
                service: g.service.to_string(),
                scope: g.scope.to_string(),
                command: format!("git lex identity grant {} --scope \"{}\"", g.service, g.scope),
                executed: false,
                ok: true,
            })
            .collect()
    };

    if dry_run {
        return Ok(GrantDefaultsReport {
            dry_run: true,
            owner_present: owner.is_some(),
            owner_repo: owner
                .as_ref()
                .and_then(|o| locate_owner_repo(paths, o).ok().flatten()),
            note: Some("Dry run: commands printed without modifying grants.json.".to_string()),
            grants: preview_items(),
        });
    }

    let Some(owner) = owner else {
        return Ok(GrantDefaultsReport {
            dry_run: false,
            owner_present: false,
            owner_repo: None,
            note: Some(format!(
                "No owner.json at {}; run `git lex identity owner` in the machine owner's repository first, or run the commands below manually from that repository.",
                owner_path.display()
            )),
            grants: preview_items(),
        });
    };

    let owner_repo = locate_owner_repo(paths, &owner)?.with_context(|| {
        format!(
            "could not locate machine owner repository (owner={}, genesis={}) in {}; register it with `subtexture store add <path>`",
            owner.owner,
            owner.genesis,
            paths.stores_registry_file().display()
        )
    })?;

    let git_lex_bin = match git_lex_override {
        Some(p) => p.to_path_buf(),
        None => resolve_binary(paths, "git-lex").context(
            "`git-lex` binary not found in PATH or ~/.cargo/bin (run `subtexture install git-lex` first)",
        )?,
    };

    let mut items = Vec::with_capacity(DEFAULT_SERVICE_GRANTS.len());
    for spec in DEFAULT_SERVICE_GRANTS {
        let cmd_str = format!(
            "git lex identity grant {} --scope \"{}\"",
            spec.service, spec.scope
        );
        let output = Command::new(&git_lex_bin)
            .current_dir(&owner_repo)
            .args(["identity", "grant", spec.service, "--scope", spec.scope])
            .output()
            .with_context(|| {
                format!(
                    "failed running `{}` in {}",
                    cmd_str,
                    owner_repo.display()
                )
            })?;

        let ok = output.status.success();
        items.push(GrantPlanItem {
            service: spec.service.to_string(),
            scope: spec.scope.to_string(),
            command: cmd_str.clone(),
            executed: true,
            ok,
        });

        if !ok {
            let stderr = String::from_utf8_lossy(&output.stderr);
            let stdout = String::from_utf8_lossy(&output.stdout);
            let detail = if !stderr.trim().is_empty() {
                stderr.trim()
            } else {
                stdout.trim()
            };
            anyhow::bail!(
                "`{}` failed in {}: {}",
                cmd_str,
                owner_repo.display(),
                detail
            );
        }
    }

    Ok(GrantDefaultsReport {
        dry_run: false,
        owner_present: true,
        owner_repo: Some(owner_repo),
        note: None,
        grants: items,
    })
}

/// Locate the machine owner's repository path by matching `owner.json` against
/// repositories registered in `stores.toml` and their `.lex/repo.yml` metadata.
pub fn locate_owner_repo(paths: &SubtexturePaths, owner: &Owner) -> Result<Option<PathBuf>> {
    let registry = StoresRegistry::load_or_default(paths)?;
    let mut address_match: Option<PathBuf> = None;

    for entry in &registry.stores {
        if !entry.path.is_dir() {
            continue;
        }
        let fields = parse_repo_yml_fields(&entry.path.join(".lex/repo.yml"));
        let repo_genesis = fields
            .get("genesis_sha")
            .or_else(|| fields.get("first_commit"))
            .cloned()
            .or_else(|| read_git_first_commit(&entry.path));

        if repo_genesis.as_deref() == Some(owner.genesis.as_str()) {
            return Ok(Some(entry.path.clone()));
        }

        let org = fields.get("squad").or_else(|| fields.get("org"));
        let store = fields.get("username").or_else(|| fields.get("store"));
        if let (Some(o), Some(s)) = (org, store) {
            let iri = StoreIdentity::new(o, s).owner_soul_iri();
            if iri == owner.owner && address_match.is_none() {
                address_match = Some(entry.path.clone());
            }
        }
    }

    Ok(address_match)
}

fn parse_repo_yml_fields(repo_yml: &Path) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let Ok(raw) = fs::read_to_string(repo_yml) else {
        return map;
    };
    for line in raw.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((k, v)) = trimmed.split_once(':') else {
            continue;
        };
        let key = k.trim();
        let val = v
            .split('#')
            .next()
            .unwrap_or("")
            .trim()
            .trim_matches('"')
            .trim_matches('\'');
        if !key.is_empty() && !val.is_empty() {
            map.insert(key.to_string(), val.to_string());
        }
    }
    map
}

fn read_git_first_commit(repo_dir: &Path) -> Option<String> {
    if !repo_dir.join(".git").exists() {
        return None;
    }
    let out = Command::new("git")
        .arg("-C")
        .arg(repo_dir)
        .args(["rev-list", "--max-parents=0", "HEAD"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .next()
        .map(str::trim)
        .filter(|s| s.len() == 40)
        .map(str::to_string)
}

/// Single security invariant result in `subtexture auth verify`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InvariantCheck {
    pub id: &'static str,
    pub description: &'static str,
    pub expected_status: u16,
    pub actual_status: u16,
    pub passed: bool,
    pub detail: String,
}

/// Non-mutating live daemon check result when `subtexture auth verify --live` runs.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveDaemonVerify {
    pub slug: &'static str,
    pub display_name: &'static str,
    pub port: u16,
    pub health_state: ProbeState,
    pub reported_auth_mode: Option<String>,
    pub whoami_path: Option<String>,
    pub whoami_status: Option<u16>,
    pub bogus_token_outcome: String,
    pub passed: bool,
}

/// Complete report emitted by `subtexture auth verify [--live]`.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthVerifyReport {
    pub ok: bool,
    pub invariants_passed: usize,
    pub invariants_total: usize,
    pub invariants: Vec<InvariantCheck>,
    pub live_requested: bool,
    pub live_daemons: Vec<LiveDaemonVerify>,
}

/// Run the isolated 12-invariant two-squad conformance suite, plus optional
/// read-only `--live` daemon probes on `127.0.0.1`.
pub async fn run_auth_verify(paths: &SubtexturePaths, live: bool) -> Result<AuthVerifyReport> {
    let cfg = GlobalConfig::load_or_default(paths)?;
    run_auth_verify_with_config(&cfg, live).await
}

/// Variant accepting an explicit `GlobalConfig` (used by unit tests for `--live` probes).
pub async fn run_auth_verify_with_config(
    cfg: &GlobalConfig,
    live: bool,
) -> Result<AuthVerifyReport> {
    let invariants = run_synthetic_conformance_suite().await?;
    let invariants_total = invariants.len();
    let invariants_passed = invariants.iter().filter(|c| c.passed).count();

    let live_daemons = if live {
        probe_live_daemons(&cfg.ports).await
    } else {
        Vec::new()
    };

    let live_ok = live_daemons.iter().all(|d| d.passed);
    let ok = invariants_passed == invariants_total && live_ok;

    Ok(AuthVerifyReport {
        ok,
        invariants_passed,
        invariants_total,
        invariants,
        live_requested: live,
        live_daemons,
    })
}

// --- Synthetic two-squad 12-invariant conformance harness ---

const ALICE_KID: &str = "aaaa1111aaaa1111aaaa1111aaaa1111aaaa1111";
const BOB_KID: &str = "bbbb2222bbbb2222bbbb2222bbbb2222bbbb2222";
const MALLORY_KID: &str = "cccc3333cccc3333cccc3333cccc3333cccc3333";
const HOSTOWNER_KID: &str = "dddd4444dddd4444dddd4444dddd4444dddd4444";
const SYNTHETIC_NOW: u64 = 1_800_000_000;

struct SyntheticIdentity {
    kid: &'static str,
    username: &'static str,
    sub: String,
    signing_key: SigningKey,
}

impl SyntheticIdentity {
    fn new(squad: &str, username: &'static str, kid: &'static str, seed_byte: u8) -> Self {
        Self {
            kid,
            username,
            sub: format!("https://subtexture.org/{squad}/{username}/soul/Soul/{username}"),
            signing_key: SigningKey::from_bytes(&[seed_byte; 32]),
        }
    }

    fn jwk_json(&self) -> serde_json::Value {
        let x = URL_SAFE_NO_PAD.encode(self.signing_key.verifying_key().as_bytes());
        serde_json::json!({
            "kty": "OKP",
            "crv": "Ed25519",
            "kid": self.kid,
            "x": x,
            "sub": self.sub,
            "username": self.username,
        })
    }

    fn mint_plain_token(&self, now: u64) -> String {
        sign_eddsa_jwt(
            &serde_json::json!({
                "alg": "EdDSA",
                "typ": "JWT",
                "kid": self.kid,
            }),
            &serde_json::json!({
                "sub": self.sub,
                "aud": AUDIENCE,
                "iat": now,
                "exp": now + 3600,
            }),
            &self.signing_key,
        )
    }
}

fn sign_eddsa_jwt(
    header: &serde_json::Value,
    claims: &serde_json::Value,
    key: &SigningKey,
) -> String {
    let h = URL_SAFE_NO_PAD.encode(serde_json::to_vec(header).expect("jwt header json"));
    let c = URL_SAFE_NO_PAD.encode(serde_json::to_vec(claims).expect("jwt claims json"));
    let signing_input = format!("{h}.{c}");
    let sig = key.sign(signing_input.as_bytes());
    let s = URL_SAFE_NO_PAD.encode(sig.to_bytes());
    format!("{signing_input}.{s}")
}

fn tamper_jwt_signature(valid_jwt: &str) -> String {
    let parts: Vec<&str> = valid_jwt.split('.').collect();
    let mut sig_bytes = URL_SAFE_NO_PAD
        .decode(parts[2])
        .expect("decode valid signature");
    sig_bytes[0] ^= 0x01;
    format!("{}.{}.{}", parts[0], parts[1], URL_SAFE_NO_PAD.encode(sig_bytes))
}

#[derive(Clone)]
struct ConformanceRouterState {
    mode: AuthMode,
    keyring: Arc<Keyring>,
    now: u64,
    alice_graphs: Vec<GraphDescriptor>,
}

fn denial_response(denial: Denial) -> Response {
    let code = StatusCode::from_u16(denial.http_status()).unwrap_or(StatusCode::FORBIDDEN);
    let mut resp = (
        code,
        Json(serde_json::json!({ "error": denial.reason() })),
    )
        .into_response();
    if let Some(www) = denial.www_authenticate() {
        if let Ok(val) = HeaderValue::from_str(&www) {
            resp.headers_mut().insert(header::WWW_AUTHENTICATE, val);
        }
    }
    resp
}

fn invalid_token_response(reason: &str) -> Response {
    let mut resp = (
        StatusCode::UNAUTHORIZED,
        Json(serde_json::json!({ "error": reason })),
    )
        .into_response();
    if let Ok(val) = HeaderValue::from_str(&www_authenticate_invalid_token(reason)) {
        resp.headers_mut().insert(header::WWW_AUTHENTICATE, val);
    }
    resp
}

fn store_for<'a>(org: &'a str, store: &'a str) -> StoreIdentity<'a> {
    let genesis = match (org, store) {
        ("alpha", "alice") => Some(ALICE_KID),
        ("alpha", "bob") => Some(BOB_KID),
        ("beta", "mallory") => Some(MALLORY_KID),
        ("alpha", "hostowner") => Some(HOSTOWNER_KID),
        _ => None,
    };
    StoreIdentity::new(org, store).with_genesis(genesis)
}

async fn route_read_graphs(
    State(state): State<ConformanceRouterState>,
    AxumPath((org, store)): AxumPath<(String, String)>,
    headers: HeaderMap,
) -> Response {
    let auth_hdr = headers.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok());
    let caller = match state.keyring.identify(auth_hdr, state.now) {
        Ok(c) => c,
        Err(e) => return invalid_token_response(&e.0),
    };
    let owner = match state.keyring.owner() {
        Ok(o) => o,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e.0 })),
            )
                .into_response()
        }
    };

    let store_id = store_for(&org, &store);
    let graphs: &[GraphDescriptor] = if org == "alpha" && store == "alice" {
        &state.alice_graphs
    } else {
        &[]
    };

    if let Err(denial) = check_store_read(
        state.mode,
        caller.as_ref(),
        &store_id,
        graphs,
        "pan:read",
        owner.as_ref(),
    ) {
        return denial_response(denial);
    }

    let allowed = match permitted_graphs(
        state.mode,
        caller.as_ref(),
        &store_id,
        graphs,
        "pan:read",
        owner.as_ref(),
    ) {
        Ok(list) => list,
        Err(denial) => return denial_response(denial),
    };

    let graph_iris: Vec<&str> = allowed.iter().map(|g| g.graph.as_str()).collect();
    (
        StatusCode::OK,
        Json(serde_json::json!({ "graphs": graph_iris })),
    )
        .into_response()
}

async fn route_write_store(
    State(state): State<ConformanceRouterState>,
    AxumPath((org, store)): AxumPath<(String, String)>,
    headers: HeaderMap,
) -> Response {
    let auth_hdr = headers.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok());
    let caller = match state.keyring.identify(auth_hdr, state.now) {
        Ok(c) => c,
        Err(e) => return invalid_token_response(&e.0),
    };
    let owner = match state.keyring.owner() {
        Ok(o) => o,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e.0 })),
            )
                .into_response()
        }
    };

    let store_id = store_for(&org, &store);
    if let Err(denial) = check_store_write(
        state.mode,
        caller.as_ref(),
        &store_id,
        "pan:write",
        owner.as_ref(),
    ) {
        return denial_response(denial);
    }

    (StatusCode::OK, Json(serde_json::json!({ "written": true }))).into_response()
}

async fn route_admin_shutdown(
    State(state): State<ConformanceRouterState>,
    headers: HeaderMap,
) -> Response {
    let auth_hdr = headers.get(header::AUTHORIZATION).and_then(|v| v.to_str().ok());
    let caller = match state.keyring.identify(auth_hdr, state.now) {
        Ok(c) => c,
        Err(e) => return invalid_token_response(&e.0),
    };
    let owner = match state.keyring.owner() {
        Ok(o) => o,
        Err(e) => {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({ "error": e.0 })),
            )
                .into_response()
        }
    };

    if let Err(denial) = check_machine_owner(state.mode, caller.as_ref(), owner.as_ref()) {
        return denial_response(denial);
    }

    (StatusCode::OK, Json(serde_json::json!({ "shutdown": true }))).into_response()
}

fn build_conformance_router(
    mode: AuthMode,
    keyring: Arc<Keyring>,
    alice_graphs: Vec<GraphDescriptor>,
) -> Router {
    let state = ConformanceRouterState {
        mode,
        keyring,
        now: SYNTHETIC_NOW,
        alice_graphs,
    };
    Router::new()
        .route("/pan/{org}/{store}/graphs", get(route_read_graphs))
        .route("/pan/{org}/{store}/write", post(route_write_store))
        .route("/pan/shutdown", post(route_admin_shutdown))
        .with_state(state)
}

async fn call_router(
    router: &Router,
    method: Method,
    uri: &str,
    bearer_token: Option<&str>,
) -> (u16, serde_json::Value) {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(tok) = bearer_token {
        builder = builder.header(header::AUTHORIZATION, format!("Bearer {tok}"));
    }
    let req = builder.body(Body::empty()).expect("build request");
    let mut svc = router.clone();
    let resp = svc.call(req).await.expect("infallible router response");
    let status = resp.status().as_u16();
    let bytes = to_bytes(resp.into_body(), 64 * 1024)
        .await
        .unwrap_or_default();
    let json = serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null);
    (status, json)
}

async fn run_synthetic_conformance_suite() -> Result<Vec<InvariantCheck>> {
    let tmp = tempfile::tempdir().context("failed creating isolated verification tempdir")?;
    let id_dir = tmp.path().join("identity");
    fs::create_dir_all(&id_dir)?;

    let alice = SyntheticIdentity::new("alpha", "alice", ALICE_KID, 0x11);
    let bob = SyntheticIdentity::new("alpha", "bob", BOB_KID, 0x22);
    let mallory = SyntheticIdentity::new("beta", "mallory", MALLORY_KID, 0x33);
    let hostowner = SyntheticIdentity::new("alpha", "hostowner", HOSTOWNER_KID, 0x44);
    let viewer_service_key = SigningKey::from_bytes(&[0x55; 32]);
    let viewer_x = URL_SAFE_NO_PAD.encode(viewer_service_key.verifying_key().as_bytes());

    let jwks_doc = serde_json::json!({
        "keys": [
            alice.jwk_json(),
            bob.jwk_json(),
            mallory.jwk_json(),
            hostowner.jwk_json(),
        ]
    });
    let jwks_path = id_dir.join("jwks.json");
    fs::write(&jwks_path, serde_json::to_vec_pretty(&jwks_doc)?)?;

    let owner_doc = Owner {
        owner: hostowner.sub.clone(),
        genesis: HOSTOWNER_KID.to_string(),
        since: SYNTHETIC_NOW - 86_400,
    };
    fs::write(
        id_dir.join("owner.json"),
        serde_json::to_vec_pretty(&owner_doc)?,
    )?;

    let grant_exp = SYNTHETIC_NOW + 30 * 86_400;
    let grant_jti = "grant-viewer-read-only";
    let grants_doc = serde_json::json!({
        "grants": [
            {
                "jti": grant_jti,
                "grantor": HOSTOWNER_KID,
                "service": "viewer",
                "scope": "pan:read",
                "x": viewer_x,
                "iat": SYNTHETIC_NOW,
                "exp": grant_exp,
            }
        ]
    });
    fs::write(
        id_dir.join("grants.json"),
        serde_json::to_vec_pretty(&grants_doc)?,
    )?;

    let alice_token = alice.mint_plain_token(SYNTHETIC_NOW);
    let tampered_token = tamper_jwt_signature(&alice_token);
    let bob_token = bob.mint_plain_token(SYNTHETIC_NOW);
    let mallory_token = mallory.mint_plain_token(SYNTHETIC_NOW);
    let hostowner_token = hostowner.mint_plain_token(SYNTHETIC_NOW);

    let grant_jwt = sign_eddsa_jwt(
        &serde_json::json!({
            "alg": "EdDSA",
            "typ": GRANT_TYP,
            "kid": HOSTOWNER_KID,
        }),
        &serde_json::json!({
            "iss": hostowner.sub,
            "sub": hostowner.sub,
            "aud": AUDIENCE,
            "jti": grant_jti,
            "service": "viewer",
            "scope": "pan:read",
            "iat": SYNTHETIC_NOW,
            "exp": grant_exp,
            "cnf": {
                "jwk": {
                    "kty": "OKP",
                    "crv": "Ed25519",
                    "x": viewer_x,
                }
            }
        }),
        &hostowner.signing_key,
    );

    let viewer_token = sign_eddsa_jwt(
        &serde_json::json!({
            "alg": "EdDSA",
            "typ": "JWT",
        }),
        &serde_json::json!({
            "iss": "service:viewer",
            "sub": hostowner.sub,
            "aud": AUDIENCE,
            "act": { "sub": "viewer" },
            "grant": grant_jwt,
            "iat": SYNTHETIC_NOW,
            "exp": SYNTHETIC_NOW + 3600,
        }),
        &viewer_service_key,
    );

    let private_graph_iri = "https://subtexture.org/alpha/alice/pan/NamedGraph/private";
    let shared_graph_iri = "https://subtexture.org/alpha/alice/pan/NamedGraph/shared";
    let alice_graphs = vec![
        GraphDescriptor {
            graph: private_graph_iri.to_string(),
            kind: Some("private-notes".to_string()),
            owner: None,
            visibility: Visibility::Private,
            readable_by: vec![],
        },
        GraphDescriptor {
            graph: shared_graph_iri.to_string(),
            kind: Some("squad-gallery".to_string()),
            owner: None,
            visibility: Visibility::Shared,
            readable_by: vec!["https://subtexture.org/alpha".to_string()],
        },
    ];

    let keyring = Arc::new(Keyring::subtexture_at(jwks_path));
    let enforced = build_conformance_router(
        AuthMode::Enforced,
        Arc::clone(&keyring),
        alice_graphs.clone(),
    );
    let permissive = build_conformance_router(AuthMode::Permissive, keyring, alice_graphs);

    let mut checks = Vec::with_capacity(12);

    // 1. 401 anonymous read in enforced
    let (code, _) = call_router(&enforced, Method::GET, "/pan/alpha/alice/graphs", None).await;
    checks.push(InvariantCheck {
        id: "enforced-anon-read-401",
        description: "Anonymous store read refused with 401 in enforced mode",
        expected_status: 401,
        actual_status: code,
        passed: code == 401,
        detail: format!("GET /pan/alpha/alice/graphs (no token) -> {code}"),
    });

    // 2. 401 anonymous write in enforced
    let (code, _) = call_router(&enforced, Method::POST, "/pan/alpha/alice/write", None).await;
    checks.push(InvariantCheck {
        id: "enforced-anon-write-401",
        description: "Anonymous store write refused with 401 in enforced mode",
        expected_status: 401,
        actual_status: code,
        passed: code == 401,
        detail: format!("POST /pan/alpha/alice/write (no token) -> {code}"),
    });

    // 3. 401 tampered token in enforced
    let (code, _) = call_router(
        &enforced,
        Method::GET,
        "/pan/alpha/alice/graphs",
        Some(&tampered_token),
    )
    .await;
    checks.push(InvariantCheck {
        id: "enforced-tampered-token-401",
        description: "Tampered Ed25519 signature refused with 401 in enforced mode",
        expected_status: 401,
        actual_status: code,
        passed: code == 401,
        detail: format!("GET /pan/alpha/alice/graphs (tampered token) -> {code}"),
    });

    // 4. 401 tampered token in permissive
    let (code, _) = call_router(
        &permissive,
        Method::GET,
        "/pan/alpha/alice/graphs",
        Some(&tampered_token),
    )
    .await;
    checks.push(InvariantCheck {
        id: "permissive-tampered-token-401",
        description: "Tampered Ed25519 signature refused with 401 in permissive mode",
        expected_status: 401,
        actual_status: code,
        passed: code == 401,
        detail: format!("GET /pan/alpha/alice/graphs (tampered token, permissive) -> {code}"),
    });

    // 5. 403 beta/mallory -> alpha/alice read in enforced
    let (code, _) = call_router(
        &enforced,
        Method::GET,
        "/pan/alpha/alice/graphs",
        Some(&mallory_token),
    )
    .await;
    checks.push(InvariantCheck {
        id: "enforced-outsider-read-403",
        description: "Cross-squad beta/mallory refused read access to alpha/alice with 403",
        expected_status: 403,
        actual_status: code,
        passed: code == 403,
        detail: format!("GET /pan/alpha/alice/graphs (beta/mallory) -> {code}"),
    });

    // 6. 200 alpha/bob -> alpha/alice shared graph with 0 private sibling leakage
    let (code, body) = call_router(
        &enforced,
        Method::GET,
        "/pan/alpha/alice/graphs",
        Some(&bob_token),
    )
    .await;
    let bob_graphs: Vec<String> = body
        .get("graphs")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|x| x.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let shared_ok = code == 200
        && bob_graphs == vec![shared_graph_iri.to_string()]
        && !bob_graphs.iter().any(|g| g == private_graph_iri);
    checks.push(InvariantCheck {
        id: "enforced-squadmate-shared-only-200",
        description: "Squadmate alpha/bob reads shared graph (200) with 0 private sibling leakage",
        expected_status: 200,
        actual_status: code,
        passed: shared_ok,
        detail: format!(
            "GET /pan/alpha/alice/graphs (alpha/bob) -> {code}, visible_graphs={}",
            bob_graphs.len()
        ),
    });

    // 7. 403 alpha/bob -> alpha/alice write in enforced
    let (code, _) = call_router(
        &enforced,
        Method::POST,
        "/pan/alpha/alice/write",
        Some(&bob_token),
    )
    .await;
    checks.push(InvariantCheck {
        id: "enforced-squadmate-write-403",
        description: "Squadmate alpha/bob refused write access to alpha/alice in enforced mode",
        expected_status: 403,
        actual_status: code,
        passed: code == 403,
        detail: format!("POST /pan/alpha/alice/write (alpha/bob, enforced) -> {code}"),
    });

    // 8. 403 alpha/bob -> alpha/alice write in permissive
    let (code, _) = call_router(
        &permissive,
        Method::POST,
        "/pan/alpha/alice/write",
        Some(&bob_token),
    )
    .await;
    checks.push(InvariantCheck {
        id: "permissive-squadmate-write-403",
        description: "Squadmate alpha/bob refused write access to alpha/alice in permissive mode",
        expected_status: 403,
        actual_status: code,
        passed: code == 403,
        detail: format!("POST /pan/alpha/alice/write (alpha/bob, permissive) -> {code}"),
    });

    // 9. 403 viewer service grant on write (after confirming viewer grant+jwt reads with 200)
    let (viewer_read_code, _) = call_router(
        &enforced,
        Method::GET,
        "/pan/alpha/alice/graphs",
        Some(&viewer_token),
    )
    .await;
    let (viewer_write_code, _) = call_router(
        &enforced,
        Method::POST,
        "/pan/alpha/alice/write",
        Some(&viewer_token),
    )
    .await;
    checks.push(InvariantCheck {
        id: "enforced-viewer-write-403",
        description: "Read-only viewer grant+jwt reads (200) and is refused store write with 403",
        expected_status: 403,
        actual_status: viewer_write_code,
        passed: viewer_read_code == 200 && viewer_write_code == 403,
        detail: format!(
            "viewer service token read -> {viewer_read_code}, POST /pan/alpha/alice/write -> {viewer_write_code}"
        ),
    });

    // 10. 403 viewer service grant on admin shutdown
    let (code, _) =
        call_router(&enforced, Method::POST, "/pan/shutdown", Some(&viewer_token)).await;
    checks.push(InvariantCheck {
        id: "enforced-viewer-admin-403",
        description: "Service token refused administrative shutdown with 403 even when granted by owner",
        expected_status: 403,
        actual_status: code,
        passed: code == 403,
        detail: format!("POST /pan/shutdown (service:viewer) -> {code}"),
    });

    // 11. 200 alpha/hostowner read (both private + shared graphs), write, and admin shutdown
    let (ho_read_code, ho_body) = call_router(
        &enforced,
        Method::GET,
        "/pan/alpha/alice/graphs",
        Some(&hostowner_token),
    )
    .await;
    let ho_graph_count = ho_body
        .get("graphs")
        .and_then(|v| v.as_array())
        .map(|a| a.len())
        .unwrap_or(0);
    let (ho_write_code, _) = call_router(
        &enforced,
        Method::POST,
        "/pan/alpha/alice/write",
        Some(&hostowner_token),
    )
    .await;
    let (ho_admin_code, _) = call_router(
        &enforced,
        Method::POST,
        "/pan/shutdown",
        Some(&hostowner_token),
    )
    .await;
    let ho_ok =
        ho_read_code == 200 && ho_graph_count == 2 && ho_write_code == 200 && ho_admin_code == 200;
    checks.push(InvariantCheck {
        id: "enforced-hostowner-full-200",
        description: "Machine owner alpha/hostowner reads all graphs, writes, and invokes admin route (200)",
        expected_status: 200,
        actual_status: ho_admin_code,
        passed: ho_ok,
        detail: format!(
            "read={ho_read_code} ({ho_graph_count} graphs), write={ho_write_code}, admin={ho_admin_code}"
        ),
    });

    // 12. 200 anonymous read in permissive
    let (code, _) = call_router(&permissive, Method::GET, "/pan/alpha/alice/graphs", None).await;
    checks.push(InvariantCheck {
        id: "permissive-anon-read-200",
        description: "Anonymous loopback store read permitted with 200 in permissive mode",
        expected_status: 200,
        actual_status: code,
        passed: code == 200,
        detail: format!("GET /pan/alpha/alice/graphs (no token, permissive) -> {code}"),
    });

    Ok(checks)
}

// --- Non-mutating live daemon verification (`--live` on 127.0.0.1) ---

const BOGUS_PROBE_BEARER: &str =
    "eyJhbGciOiJFZERTQSIsInR5cCI6IkpXVCIsImtpZCI6IjAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAwMDAifQ.eyJzdWIiOiJodHRwczovL3JlcG9sZXguYWkvYWxwaGEvYWxpY2Uvc291bC9Tb3VsL2FsaWNlIiwiYXVkIjoic3VidGV4dHVyZSIsImlhdCI6MSwiZXhwIjoxfQ.AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA";

async fn probe_live_daemons(ports: &crate::config::PortsConfig) -> Vec<LiveDaemonVerify> {
    let client = reqwest::Client::builder()
        .timeout(HEALTH_PROBE_TIMEOUT)
        .build()
        .expect("reqwest client build");

    let mut tasks = Vec::with_capacity(SERVICE_CATALOG.len());
    for spec in SERVICE_CATALOG {
        let client = client.clone();
        let port = ports.port_for(spec.slug).unwrap_or(0);
        tasks.push(tokio::spawn(async move {
            probe_one_live_daemon(&client, spec, port).await
        }));
    }

    let mut out = Vec::new();
    for task in tasks {
        if let Ok(Some(item)) = task.await {
            out.push(item);
        }
    }
    out
}

fn candidate_whoami_paths(spec: &ServiceSpec) -> Vec<String> {
    let mut paths = vec![format!("/{}/whoami", spec.display_name)];
    if spec.slug != spec.display_name {
        paths.push(format!("/{}/whoami", spec.slug));
    }
    paths.push("/whoami".to_string());
    paths
}

async fn probe_one_live_daemon(
    client: &reqwest::Client,
    spec: &'static ServiceSpec,
    port: u16,
) -> Option<LiveDaemonVerify> {
    if port == 0 {
        return None;
    }
    let health = probe_one(client, spec, "127.0.0.1", port).await;
    if !health.state.is_running() {
        return None;
    }

    for path in candidate_whoami_paths(spec) {
        let url = format!("http://127.0.0.1:{port}{path}");
        let Ok(resp) = client
            .get(&url)
            .header(
                reqwest::header::AUTHORIZATION,
                format!("Bearer {BOGUS_PROBE_BEARER}"),
            )
            .send()
            .await
        else {
            break;
        };

        let code = resp.status().as_u16();
        if code == 404 {
            continue;
        }
        if code == 401 {
            return Some(LiveDaemonVerify {
                slug: spec.slug,
                display_name: spec.display_name,
                port,
                health_state: health.state,
                reported_auth_mode: health.auth_mode,
                whoami_path: Some(path),
                whoami_status: Some(401),
                bogus_token_outcome: "rejected-401".to_string(),
                passed: true,
            });
        }
        if (200..300).contains(&code) {
            let body = resp
                .json::<serde_json::Value>()
                .await
                .unwrap_or(serde_json::Value::Null);
            let known_false = body.get("known").and_then(|v| v.as_bool()) == Some(false);
            return Some(LiveDaemonVerify {
                slug: spec.slug,
                display_name: spec.display_name,
                port,
                health_state: health.state,
                reported_auth_mode: health.auth_mode,
                whoami_path: Some(path),
                whoami_status: Some(code),
                bogus_token_outcome: if known_false {
                    "known-false".to_string()
                } else {
                    "unexpected-200-without-known-false".to_string()
                },
                passed: known_false,
            });
        }

        return Some(LiveDaemonVerify {
            slug: spec.slug,
            display_name: spec.display_name,
            port,
            health_state: health.state,
            reported_auth_mode: health.auth_mode,
            whoami_path: Some(path),
            whoami_status: Some(code),
            bogus_token_outcome: format!("unexpected-status-{code}"),
            passed: false,
        });
    }

    Some(LiveDaemonVerify {
        slug: spec.slug,
        display_name: spec.display_name,
        port,
        health_state: health.state,
        reported_auth_mode: health.auth_mode,
        whoami_path: None,
        whoami_status: None,
        bogus_token_outcome: "no-whoami-route".to_string(),
        passed: true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{init_subtexture_home, InitOptions, PortsConfig};

    #[test]
    fn auth_mode_switch_persists_atomically_and_rejects_invalid_values() {
        let tmp = tempfile::tempdir().unwrap();
        let paths = SubtexturePaths::for_home(tmp.path());
        init_subtexture_home(&paths, &InitOptions::default()).unwrap();

        assert!(set_auth_mode_with_env(&paths, "typo", None).is_err());

        let rep = set_auth_mode_with_env(&paths, "enforced", Some("permissive")).unwrap();
        assert_eq!(rep.previous_mode, "permissive");
        assert_eq!(rep.auth_mode, "enforced");
        assert!(rep.changed);
        assert_eq!(paths.auth_mode_from_file().unwrap(), AuthMode::Enforced);
        assert!(rep
            .guidance
            .iter()
            .any(|g| g.contains("SUBTEXTURE_AUTH_MODE")));
    }

    #[tokio::test]
    async fn auth_status_reports_env_override_keyring_and_active_grants() {
        let tmp = tempfile::tempdir().unwrap();
        let paths = SubtexturePaths::for_home(tmp.path());
        init_subtexture_home(&paths, &InitOptions::default()).unwrap();

        let id_dir = paths.identity_dir();
        let alice = SyntheticIdentity::new("alpha", "alice", ALICE_KID, 0x11);
        fs::write(
            id_dir.join("jwks.json"),
            serde_json::to_vec(&serde_json::json!({ "keys": [alice.jwk_json()] })).unwrap(),
        )
        .unwrap();
        fs::write(
            id_dir.join("owner.json"),
            serde_json::to_vec(&Owner {
                owner: alice.sub.clone(),
                genesis: ALICE_KID.to_string(),
                since: 100,
            })
            .unwrap(),
        )
        .unwrap();
        let now = now_unix_secs();
        fs::write(
            id_dir.join("grants.json"),
            serde_json::to_vec(&serde_json::json!({
                "grants": [
                    {
                        "jti": "active-1",
                        "grantor": ALICE_KID,
                        "service": "punctumd",
                        "scope": "pan:read",
                        "x": "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
                        "iat": now,
                        "exp": now + 10 * 86_400
                    },
                    {
                        "jti": "revoked-2",
                        "grantor": ALICE_KID,
                        "service": "horaed",
                        "scope": "pan:write",
                        "x": "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
                        "iat": now,
                        "exp": now + 10 * 86_400,
                        "ended": now
                    }
                ]
            }))
            .unwrap(),
        )
        .unwrap();

        let unused_ports = PortsConfig {
            gitlex: 0,
            ravel: 0,
            pan: 0,
            syrinx: 0,
            punctum: 0,
            horae: 0,
            iris: 0,
            arke: 0,
            copia: 0,
            subtexture_ui: 0,
            punctum_ui: 0,
        };
        let mut cfg = GlobalConfig::load_or_default(&paths).unwrap();
        cfg.ports = unused_ports;
        cfg.save_atomic(&paths.global_config_file()).unwrap();

        let status = collect_auth_status_with_env(&paths, Some("enforced"))
            .await
            .unwrap();
        assert_eq!(status.auth_mode, "enforced");
        assert_eq!(status.config_auth_mode, "permissive");
        assert!(status.overridden_by_env);
        assert!(status.owner_exists);
        assert!(status.jwks_exists);
        assert_eq!(status.jwks_key_count, 1);
        assert_eq!(status.total_grant_records, 2);
        assert_eq!(status.active_grants.len(), 1);
        assert_eq!(status.active_grants[0].service, "punctumd");
    }

    #[cfg(unix)]
    #[test]
    fn grant_defaults_previews_when_owner_absent_and_executes_in_owner_repo() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = tempfile::tempdir().unwrap();
        let paths = SubtexturePaths::for_home(tmp.path());
        init_subtexture_home(&paths, &InitOptions::default()).unwrap();

        // Without owner.json, returns the 8 exact Section 10.2 commands unexecuted.
        let preview = run_grant_defaults(&paths, false).unwrap();
        assert!(!preview.owner_present);
        assert_eq!(preview.grants.len(), 8);
        assert!(preview.grants.iter().all(|g| !g.executed));
        assert_eq!(
            preview.grants[0].command,
            "git lex identity grant subtexture-ui --scope \"git-lex:read ravel:read pan:read pan:write syrinx:read horae:read punctum:read punctum:write iris:read arke:read\""
        );
        assert_eq!(
            preview.grants[4].command,
            "git lex identity grant horaed --scope \"pan:read pan:write iris:use arke:use\""
        );

        // Register alpha/hostowner in stores.toml + .lex/repo.yml + owner.json.
        let owner_repo = tmp.path().join("repos/hostowner");
        fs::create_dir_all(owner_repo.join(".lex")).unwrap();
        fs::write(
            owner_repo.join(".lex/repo.yml"),
            format!(
                "name: hostowner\nsquad: alpha\nusername: hostowner\ngenesis_sha: {HOSTOWNER_KID}\n"
            ),
        )
        .unwrap();
        let mut reg = StoresRegistry::load_or_default(&paths).unwrap();
        reg.add_path(&owner_repo).unwrap();
        reg.save_atomic(&paths.stores_registry_file()).unwrap();

        fs::write(
            paths.identity_dir().join("owner.json"),
            serde_json::to_vec(&Owner {
                owner: "https://subtexture.org/alpha/hostowner/soul/Soul/hostowner".into(),
                genesis: HOSTOWNER_KID.into(),
                since: 1,
            })
            .unwrap(),
        )
        .unwrap();

        let log_file = tmp.path().join("grants-invocations.log");
        let stub = tmp.path().join("fake-git-lex-grant.sh");
        let script = format!(
            "#!/bin/sh\nprintf '%s|%s\\n' \"$(pwd)\" \"$*\" >> \"{}\"\n",
            log_file.display()
        );
        fs::write(&stub, script).unwrap();
        fs::set_permissions(&stub, fs::Permissions::from_mode(0o755)).unwrap();

        let executed = run_grant_defaults_with_bin(&paths, false, Some(&stub)).unwrap();
        assert!(executed.owner_present);
        assert_eq!(executed.grants.len(), 8);
        assert!(executed.grants.iter().all(|g| g.executed && g.ok));

        let lines: Vec<String> = fs::read_to_string(&log_file)
            .unwrap()
            .lines()
            .map(str::to_string)
            .collect();
        assert_eq!(lines.len(), 8);
        let canonical_owner = fs::canonicalize(&owner_repo).unwrap();
        assert!(lines[0].starts_with(&format!("{}|identity grant subtexture-ui", canonical_owner.display())));
        assert!(lines[4].ends_with("identity grant horaed --scope pan:read pan:write iris:use arke:use"));
        assert!(lines[7].ends_with("identity grant iris --scope arke:use"));
    }

    #[tokio::test]
    async fn verify_passes_all_12_invariants_and_probes_live_daemons() {
        let pan_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let pan_port = pan_listener.local_addr().unwrap().port();
        let pan_app = Router::new()
            .route(
                "/pan/health",
                get(|| async {
                    Json(serde_json::json!({
                        "version": "0.3.0",
                        "authMode": "enforced"
                    }))
                }),
            )
            .route(
                "/pan/whoami",
                get(|| async {
                    (
                        StatusCode::UNAUTHORIZED,
                        Json(serde_json::json!({ "error": "invalid_token" })),
                    )
                }),
            );
        tokio::spawn(async move {
            axum::serve(pan_listener, pan_app).await.unwrap();
        });

        let gitlex_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let gitlex_port = gitlex_listener.local_addr().unwrap().port();
        let gitlex_app = Router::new()
            .route(
                "/git-lex/health",
                get(|| async {
                    Json(serde_json::json!({
                        "version": "0.3.0",
                        "authMode": "permissive"
                    }))
                }),
            )
            .route(
                "/git-lex/whoami",
                get(|| async {
                    Json(serde_json::json!({
                        "known": false,
                        "why": "signature invalid"
                    }))
                }),
            );
        tokio::spawn(async move {
            axum::serve(gitlex_listener, gitlex_app).await.unwrap();
        });

        let cfg = GlobalConfig {
            ports: PortsConfig {
                gitlex: gitlex_port,
                ravel: 0,
                pan: pan_port,
                syrinx: 0,
                punctum: 0,
                horae: 0,
                iris: 0,
                arke: 0,
                copia: 0,
                subtexture_ui: 0,
                punctum_ui: 0,
            },
            ..GlobalConfig::default()
        };

        let report = run_auth_verify_with_config(&cfg, true).await.unwrap();
        assert!(report.ok);
        assert_eq!(report.invariants_total, 12);
        assert_eq!(report.invariants_passed, 12);
        assert_eq!(report.live_daemons.len(), 2);
        assert!(report
            .live_daemons
            .iter()
            .any(|d| d.slug == "pan" && d.bogus_token_outcome == "rejected-401" && d.passed));
        assert!(report
            .live_daemons
            .iter()
            .any(|d| d.slug == "gitlex" && d.bogus_token_outcome == "known-false" && d.passed));
    }
}
