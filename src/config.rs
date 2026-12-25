//! Global Subtexture TOML configuration (`~/.config/subtexture/config.toml`)
//! and host directory initialization (`subtexture init`).

use crate::registry::StoresRegistry;
use crate::supervisor::resolve_binary;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use tessera::paths::SubtexturePaths;

/// Default kit passed to `git lex init` when `subtexture init <dir>` omits `--kit`.
pub const DEFAULT_INIT_KIT: &str = "soul";

/// Default loopback host used across local Subtexture services.
pub const DEFAULT_BIND_HOST: &str = "127.0.0.1";

/// Shared port table in `~/.config/subtexture/config.toml`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct PortsConfig {
    #[serde(alias = "git-lex")]
    pub gitlex: u16,
    pub ravel: u16,
    pub pan: u16,
    pub syrinx: u16,
    pub punctum: u16,
    pub horae: u16,
    pub iris: u16,
    pub arke: u16,
    pub copia: u16,
    #[serde(alias = "subtexture-ui")]
    pub subtexture_ui: u16,
    #[serde(alias = "punctum-ui")]
    pub punctum_ui: u16,
}

impl Default for PortsConfig {
    fn default() -> Self {
        Self {
            syrinx: 7400,
            gitlex: 7401,
            ravel: 7402,
            pan: 7403,
            punctum: 7404,
            horae: 7405,
            iris: 7406,
            arke: 7407,
            subtexture_ui: 8400,
            copia: 8401,
            punctum_ui: 8402,
        }
    }
}

impl PortsConfig {
    /// Look up the configured port for a service slug.
    pub fn port_for(&self, slug: &str) -> Option<u16> {
        match slug {
            "gitlex" | "git-lex" => Some(self.gitlex),
            "ravel" => Some(self.ravel),
            "pan" => Some(self.pan),
            "syrinx" => Some(self.syrinx),
            "punctum" => Some(self.punctum),
            "horae" => Some(self.horae),
            "iris" => Some(self.iris),
            "arke" => Some(self.arke),
            "copia" => Some(self.copia),
            "subtexture-ui" => Some(self.subtexture_ui),
            "punctum-ui" => Some(self.punctum_ui),
            _ => None,
        }
    }
}

/// Top-level Subtexture configuration (`~/.config/subtexture/config.toml`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GlobalConfig {
    /// `"permissive"` (local development default) or `"enforced"`.
    pub auth_mode: String,
    /// Loopback bind address for local services.
    pub bind_host: String,
    /// Optional default root directory containing familiar/project repositories.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub agents_root: Option<PathBuf>,
    /// Optional `org/store` judge passed to `subtexture-ui --punctum-judge`.
    /// When omitted, `subtexture up` derives it from `identity/owner.json`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub punctum_judge: Option<String>,
    /// Shared service ports.
    pub ports: PortsConfig,
}

impl Default for GlobalConfig {
    fn default() -> Self {
        Self {
            auth_mode: "permissive".to_string(),
            bind_host: DEFAULT_BIND_HOST.to_string(),
            agents_root: None,
            punctum_judge: None,
            ports: PortsConfig::default(),
        }
    }
}

impl GlobalConfig {
    /// Load `config.toml` from `paths.global_config_file()`, returning defaults
    /// when the file has not been created yet.
    pub fn load_or_default(paths: &SubtexturePaths) -> Result<Self> {
        let path = paths.global_config_file();
        if !path.exists() {
            return Ok(Self::default());
        }
        Self::load_from_file(&path)
    }

    /// Parse `GlobalConfig` strictly from an existing TOML file.
    pub fn load_from_file(path: &Path) -> Result<Self> {
        let raw = fs::read_to_string(path)
            .with_context(|| format!("failed reading {}", path.display()))?;
        toml::from_str(&raw).with_context(|| format!("invalid TOML in {}", path.display()))
    }

    /// Persist `GlobalConfig` atomically to `path`.
    pub fn save_atomic(&self, path: &Path) -> Result<()> {
        let body = toml::to_string_pretty(self).context("failed serializing config.toml")?;
        write_atomic(path, body.as_bytes())
    }
}

/// Options controlling `subtexture init`.
#[derive(Clone, Debug, Default)]
pub struct InitOptions {
    pub overwrite_config: bool,
    pub import_legacy_repos: bool,
    pub auth_mode: Option<String>,
    pub agents_root: Option<PathBuf>,
}

/// Summary returned by `init_subtexture_home`.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InitReport {
    pub config_dir: PathBuf,
    pub state_dir: PathBuf,
    pub config_file: PathBuf,
    pub config_written: bool,
    pub stores_file: PathBuf,
    pub stores_imported: usize,
    pub total_stores: usize,
    pub identity_files_imported: usize,
    pub secrets_dir: PathBuf,
    pub identity_dir: PathBuf,
}

/// Initialize `~/.config/subtexture/` and `~/.local/state/subtexture/` idempotently.
pub fn init_subtexture_home(paths: &SubtexturePaths, opts: &InitOptions) -> Result<InitReport> {
    let config_dir = paths.subtexture_config_dir();
    let state_dir = paths.subtexture_state_dir();
    let secrets_dir = paths.secrets_dir();
    let identity_dir = config_dir.join("identity");
    let run_dir = paths.run_dir();
    let logs_dir = paths.logs_dir();

    for dir in [&config_dir, &state_dir, &run_dir, &logs_dir] {
        fs::create_dir_all(dir)
            .with_context(|| format!("failed creating directory {}", dir.display()))?;
    }
    create_restricted_dir(&secrets_dir)?;
    create_restricted_dir(&identity_dir)?;

    let mut identity_files_imported = 0usize;
    if opts.import_legacy_repos {
        let legacy_identity = paths.home_dir().join(".lex/identity");
        if legacy_identity.is_dir() && legacy_identity != identity_dir {
            identity_files_imported =
                copy_missing_tree(&legacy_identity, &identity_dir)?;
        }
    }

    let config_file = paths.global_config_file();
    let mut cfg = if config_file.exists() && !opts.overwrite_config {
        GlobalConfig::load_from_file(&config_file)?
    } else {
        GlobalConfig::default()
    };

    let mut mutated = !config_file.exists() || opts.overwrite_config;
    if let Some(ref mode) = opts.auth_mode {
        validate_auth_mode(mode)?;
        if cfg.auth_mode != *mode {
            cfg.auth_mode = mode.clone();
            mutated = true;
        }
    }
    if let Some(ref root) = opts.agents_root {
        if cfg.agents_root.as_ref() != Some(root) {
            cfg.agents_root = Some(root.clone());
            mutated = true;
        }
    }
    if mutated {
        cfg.save_atomic(&config_file)?;
    }

    let stores_file = paths.stores_registry_file();
    let mut registry = if stores_file.exists() {
        StoresRegistry::load_from_file(&stores_file)?
    } else {
        StoresRegistry::default()
    };
    let mut imported = 0usize;
    if opts.import_legacy_repos {
        let legacy = paths.legacy_repos_json();
        if legacy.exists() {
            imported = registry.import_legacy_repos_json(&legacy)?;
        }
    }
    if !stores_file.exists() || imported > 0 {
        registry.save_atomic(&stores_file)?;
    }

    Ok(InitReport {
        config_dir,
        state_dir,
        config_file,
        config_written: mutated,
        stores_file,
        stores_imported: imported,
        total_stores: registry.stores.len(),
        identity_files_imported,
        secrets_dir,
        identity_dir,
    })
}

fn copy_missing_tree(src_dir: &Path, dst_dir: &Path) -> Result<usize> {
    fs::create_dir_all(dst_dir)?;
    let mut copied = 0usize;
    for entry in fs::read_dir(src_dir)? {
        let entry = entry?;
        let src_path = entry.path();
        let dst_path = dst_dir.join(entry.file_name());
        let file_type = entry.file_type()?;
        if file_type.is_dir() {
            copied += copy_missing_tree(&src_path, &dst_path)?;
        } else if file_type.is_file() && !dst_path.exists() {
            fs::copy(&src_path, &dst_path).with_context(|| {
                format!(
                    "failed copying {} -> {}",
                    src_path.display(),
                    dst_path.display()
                )
            })?;
            if let Ok(meta) = fs::metadata(&src_path) {
                let _ = fs::set_permissions(&dst_path, meta.permissions());
            }
            copied += 1;
        }
    }
    Ok(copied)
}

pub fn validate_auth_mode(mode: &str) -> Result<()> {
    tessera::AuthMode::parse(mode)
        .map(|_| ())
        .map_err(|e| anyhow::anyhow!(e.to_string()))
}

/// Options controlling `subtexture init <dir>` repository initialization + registration.
#[derive(Clone, Debug)]
pub struct RepoInitOptions {
    pub dir: PathBuf,
    pub kit: Option<String>,
    pub org: Option<String>,
    pub store: Option<String>,
    pub agent_name: Option<String>,
    /// Pass `--restart` to `<app> store add` so newly initialized app stores are served immediately.
    pub restart: bool,
    pub home: InitOptions,
}

/// Outcome of running `<app> store add <dir>` during `subtexture init <dir>`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStoreOutcome {
    pub app: String,
    pub status: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub detail: Option<String>,
}

/// Summary returned by `run_app_store_passthrough` (`subtexture pan|ravel store ...`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppStorePassthroughReport {
    pub app: String,
    pub exit_code: i32,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registered_path: Option<PathBuf>,
    pub store_added: bool,
}

/// JSON line emitted on stdout by `git lex init ... --yes --json`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GitLexInitOutput {
    pub ok: bool,
    #[serde(default)]
    pub path: Option<PathBuf>,
    #[serde(default)]
    pub org: Option<String>,
    #[serde(default)]
    pub store: Option<String>,
    #[serde(default)]
    pub kit: Option<String>,
    #[serde(default)]
    pub kits: Vec<String>,
    #[serde(default)]
    pub is_soul: bool,
    #[serde(default)]
    pub address: Option<String>,
    #[serde(default)]
    pub message: Option<String>,
}

/// Combined summary returned when `subtexture init <dir>` initializes Subtexture
/// host directories, delegates repository creation to `git lex init` (when `.lex/repo.yml`
/// does not already exist), registers the path in `stores.toml`, and runs `<app> store add`
/// for each installed app.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DelegatedInitReport {
    pub home: InitReport,
    pub path: PathBuf,
    pub org: String,
    pub store: String,
    pub kit: String,
    pub kits: Vec<String>,
    pub is_soul: bool,
    pub address: Option<String>,
    pub git_lex_skipped: bool,
    pub store_added: bool,
    pub total_stores: usize,
    pub app_stores: Vec<AppStoreOutcome>,
}

/// Installed apps that participate in `subtexture init <dir>` via `<app> store add <dir>`.
const STORE_APPS: &[&str] = &["pan", "ravel"];

/// Ensure `init_subtexture_home` has run, delegate repository initialization to
/// `git lex init <dir>` (unless `<dir>/.lex/repo.yml` already exists), register
/// the path in `stores.toml`, and invoke `<app> store add <dir>` for each installed app.
pub fn init_repo_delegated(
    paths: &SubtexturePaths,
    opts: &RepoInitOptions,
) -> Result<DelegatedInitReport> {
    let repo_yml_exists = opts.dir.join(".lex/repo.yml").is_file();
    let git_lex_bin = if repo_yml_exists {
        resolve_binary(paths, "git-lex")
    } else {
        Some(resolve_binary(paths, "git-lex").context(
            "`git-lex` binary not found in PATH or ~/.cargo/bin (run `subtexture install git-lex` first)",
        )?)
    };
    let app_bins: Vec<(&str, PathBuf)> = STORE_APPS
        .iter()
        .filter_map(|&app| resolve_binary(paths, app).map(|bin| (app, bin)))
        .collect();
    init_repo_with_bins(paths, opts, git_lex_bin.as_deref(), &app_bins)
}

/// Variant of [`init_repo_delegated`] accepting an explicit `git-lex` binary path
/// (without invoking external app binaries).
pub fn init_repo_with_git_lex(
    paths: &SubtexturePaths,
    opts: &RepoInitOptions,
    git_lex_bin: &Path,
) -> Result<DelegatedInitReport> {
    init_repo_with_bins(paths, opts, Some(git_lex_bin), &[])
}

/// Variant of [`init_repo_delegated`] accepting explicit `git-lex` and `<app>` binary paths.
pub fn init_repo_with_bins(
    paths: &SubtexturePaths,
    opts: &RepoInitOptions,
    git_lex_bin: Option<&Path>,
    app_bins: &[(&str, PathBuf)],
) -> Result<DelegatedInitReport> {
    let mut home = init_subtexture_home(paths, &opts.home)?;
    let kit_default = opts
        .kit
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(DEFAULT_INIT_KIT);

    let repo_yml = opts.dir.join(".lex/repo.yml");
    let (raw_path, org, store, kit, kits, is_soul, address, git_lex_skipped) =
        if repo_yml.is_file() {
            let meta = read_repo_yml_identity(&repo_yml)?;
            let org = meta.org.or_else(|| opts.org.clone()).unwrap_or_default();
            let store = meta
                .store
                .or_else(|| opts.store.clone())
                .unwrap_or_default();
            let kit = meta.kit.unwrap_or_else(|| kit_default.to_string());
            let is_soul = kit == "soul" || opts.dir.join("SOUL.md").is_file();
            let address = if !org.is_empty() && !store.is_empty() {
                Some(format!("https://subtexture.org/{org}/{store}/"))
            } else {
                None
            };
            (
                opts.dir.clone(),
                org,
                store,
                kit,
                Vec::new(),
                is_soul,
                address,
                true,
            )
        } else {
            let git_lex_bin = git_lex_bin.context(
                "`git-lex` binary not found in PATH or ~/.cargo/bin (run `subtexture install git-lex` first)",
            )?;
            let mut cmd = Command::new(git_lex_bin);
            cmd.arg("init")
                .arg(&opts.dir)
                .arg("--kit")
                .arg(kit_default);
            if let Some(ref org) = opts.org {
                cmd.arg("--org").arg(org);
            }
            if let Some(ref store) = opts.store {
                cmd.arg("--store").arg(store);
            }
            if let Some(ref agent_name) = opts.agent_name {
                cmd.arg("--agent-name").arg(agent_name);
            }
            cmd.arg("--yes").arg("--json");

            let output = cmd
                .output()
                .with_context(|| format!("failed invoking {}", git_lex_bin.display()))?;
            let stdout = String::from_utf8_lossy(&output.stdout);
            let stderr = String::from_utf8_lossy(&output.stderr);

            let parsed = parse_git_lex_init_json(&stdout).with_context(|| {
                format!(
                    "failed parsing `git lex init --json` stdout (exit={:?}, stderr={})",
                    output.status.code(),
                    stderr.trim()
                )
            })?;

            if !parsed.ok || !output.status.success() {
                let msg = parsed
                    .message
                    .filter(|m| !m.trim().is_empty())
                    .unwrap_or_else(|| stderr.trim().to_string());
                anyhow::bail!("git lex init failed: {msg}");
            }

            (
                parsed.path.unwrap_or_else(|| opts.dir.clone()),
                parsed.org.unwrap_or_default(),
                parsed.store.unwrap_or_default(),
                parsed.kit.unwrap_or_else(|| kit_default.to_string()),
                parsed.kits,
                parsed.is_soul,
                parsed.address,
                false,
            )
        };

    let stores_file = paths.stores_registry_file();
    let mut registry = StoresRegistry::load_or_default(paths)?;
    let store_added = registry.add_path(&raw_path)?;
    registry.save_atomic(&stores_file)?;

    let canonical_path = fs::canonicalize(&raw_path).unwrap_or(raw_path);
    let total_stores = registry.stores.len();
    home.total_stores = total_stores;

    let mut app_stores = Vec::with_capacity(app_bins.len());
    for (app, bin) in app_bins {
        app_stores.push(invoke_app_store_add(app, bin, &canonical_path, opts.restart));
    }

    Ok(DelegatedInitReport {
        home,
        path: canonical_path,
        org,
        store,
        kit,
        kits,
        is_soul,
        address,
        git_lex_skipped,
        store_added,
        total_stores,
        app_stores,
    })
}

fn invoke_app_store_add(
    app: &str,
    bin: &Path,
    repo_dir: &Path,
    restart: bool,
) -> AppStoreOutcome {
    let mut cmd = Command::new(bin);
    cmd.arg("store").arg("add").arg(repo_dir);
    if restart {
        cmd.arg("--restart");
    }
    match cmd.output() {
        Ok(out) if out.status.success() => {
            let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
            AppStoreOutcome {
                app: app.to_string(),
                status: "added".to_string(),
                detail: if stdout.is_empty() {
                    None
                } else {
                    Some(stdout)
                },
            }
        }
        Ok(out) => {
            let stderr = String::from_utf8_lossy(&out.stderr).trim().to_string();
            let stdout = String::from_utf8_lossy(&out.stdout).trim().to_string();
            let msg = if !stderr.is_empty() { stderr } else { stdout };
            let lower = msg.to_lowercase();
            if lower.contains("unrecognized subcommand")
                || lower.contains("unknown command")
                || lower.contains("unknown subcommand")
            {
                AppStoreOutcome {
                    app: app.to_string(),
                    status: "skipped".to_string(),
                    detail: Some("installed binary does not support `store add` yet".to_string()),
                }
            } else {
                AppStoreOutcome {
                    app: app.to_string(),
                    status: "failed".to_string(),
                    detail: Some(msg),
                }
            }
        }
        Err(err) => AppStoreOutcome {
            app: app.to_string(),
            status: "failed".to_string(),
            detail: Some(format!("failed invoking {}: {err}", bin.display())),
        },
    }
}

/// Forward `subtexture <app> store <args...>` to the installed `<app>` binary,
/// and when `add <dir>` succeeds (without `--dry-run`), register `<dir>` in `stores.toml`.
pub fn run_app_store_passthrough(
    paths: &SubtexturePaths,
    app: &str,
    args: &[String],
) -> Result<AppStorePassthroughReport> {
    let bin = resolve_binary(paths, app).with_context(|| {
        format!("`{app}` binary not found in PATH or ~/.cargo/bin (run `subtexture install {app}` first)")
    })?;
    run_app_store_passthrough_with_bin(paths, app, &bin, args)
}

/// Variant of [`run_app_store_passthrough`] accepting an explicit `<app>` binary path.
pub fn run_app_store_passthrough_with_bin(
    paths: &SubtexturePaths,
    app: &str,
    bin: &Path,
    args: &[String],
) -> Result<AppStorePassthroughReport> {
    let status = Command::new(bin)
        .arg("store")
        .args(args)
        .status()
        .with_context(|| format!("failed invoking {}", bin.display()))?;
    let exit_code = status.code().unwrap_or(1);

    let mut registered_path = None;
    let mut store_added = false;
    if status.success() && args.first().map(String::as_str) == Some("add") {
        let dry_run = args.iter().any(|a| a == "--dry-run");
        if !dry_run {
            let target = extract_store_add_path(&args[1..])
                .unwrap_or_else(|| PathBuf::from("."));
            // `stores.toml` is the soul/repo registry; plain non-repo folders
            // (e.g. standalone Pan corpora) are tracked in the app's own config.
            if target.join(".lex/repo.yml").is_file() {
                let stores_file = paths.stores_registry_file();
                let mut registry = StoresRegistry::load_or_default(paths)?;
                store_added = registry.add_path(&target)?;
                registry.save_atomic(&stores_file)?;
                registered_path = Some(fs::canonicalize(&target).unwrap_or(target));
            }
        }
    }

    Ok(AppStorePassthroughReport {
        app: app.to_string(),
        exit_code,
        registered_path,
        store_added,
    })
}

/// Extract the optional positional `<path>` argument after `<app> store add`.
fn extract_store_add_path(args: &[String]) -> Option<PathBuf> {
    let value_flags = ["--org", "--name", "--owner", "--visibility", "--reader"];
    let mut i = 0;
    while i < args.len() {
        let arg = args[i].as_str();
        if arg == "--" {
            return args.get(i + 1).map(PathBuf::from);
        }
        if value_flags.contains(&arg) {
            i += 2;
            continue;
        }
        if arg.starts_with('-') {
            i += 1;
            continue;
        }
        return Some(PathBuf::from(arg));
    }
    None
}

#[derive(Default)]
struct RepoYmlIdentity {
    org: Option<String>,
    store: Option<String>,
    kit: Option<String>,
}

fn read_repo_yml_identity(path: &Path) -> Result<RepoYmlIdentity> {
    let raw = fs::read_to_string(path)
        .with_context(|| format!("failed reading {}", path.display()))?;
    let mut id = RepoYmlIdentity::default();
    for line in raw.lines() {
        // Only inspect top-level `key: value` entries.
        if line.starts_with(' ') || line.starts_with('\t') {
            continue;
        }
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((k, v)) = trimmed.split_once(':') else {
            continue;
        };
        let val = v
            .split('#')
            .next()
            .unwrap_or("")
            .trim()
            .trim_matches('"')
            .trim_matches('\'')
            .to_string();
        if val.is_empty() {
            continue;
        }
        match k.trim() {
            "squad" | "org" if id.org.is_none() => id.org = Some(val),
            "username" | "store" if id.store.is_none() => id.store = Some(val),
            "kit" if id.kit.is_none() => id.kit = Some(val),
            _ => {}
        }
    }
    Ok(id)
}

pub fn parse_git_lex_init_json(stdout: &str) -> Result<GitLexInitOutput> {
    let trimmed = stdout.trim();
    if let Ok(parsed) = serde_json::from_str::<GitLexInitOutput>(trimmed) {
        return Ok(parsed);
    }
    for line in trimmed.lines().rev() {
        let candidate = line.trim();
        if candidate.starts_with('{') && candidate.ends_with('}') {
            if let Ok(parsed) = serde_json::from_str::<GitLexInitOutput>(candidate) {
                return Ok(parsed);
            }
        }
    }
    anyhow::bail!("no JSON object found on stdout")
}

/// Write `bytes` to `target` via a sibling temporary file + atomic rename.
pub(crate) fn write_atomic(target: &Path, bytes: &[u8]) -> Result<()> {
    let parent = target
        .parent()
        .context("target file path has no parent directory")?;
    fs::create_dir_all(parent)
        .with_context(|| format!("failed creating parent directory {}", parent.display()))?;
    let file_name = target
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or("config.toml");
    let tmp = parent.join(format!(".{file_name}.tmp.{}", std::process::id()));
    fs::write(&tmp, bytes)
        .with_context(|| format!("failed writing temporary file {}", tmp.display()))?;
    fs::rename(&tmp, target)
        .with_context(|| format!("failed renaming {} -> {}", tmp.display(), target.display()))?;
    Ok(())
}

fn create_restricted_dir(dir: &Path) -> Result<()> {
    fs::create_dir_all(dir)
        .with_context(|| format!("failed creating restricted directory {}", dir.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(dir, fs::Permissions::from_mode(0o700))
            .with_context(|| format!("failed setting 0700 mode on {}", dir.display()))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_creates_expected_layout_and_preserves_overrides() {
        let tmp = tempfile::tempdir().unwrap();
        let paths = SubtexturePaths::for_home(tmp.path());

        let rep1 = init_subtexture_home(
            &paths,
            &InitOptions {
                auth_mode: Some("enforced".into()),
                ..Default::default()
            },
        )
        .unwrap();
        assert!(rep1.config_written);
        assert!(paths.global_config_file().exists());
        assert!(paths.stores_registry_file().exists());

        let cfg = GlobalConfig::load_or_default(&paths).unwrap();
        assert_eq!(cfg.auth_mode, "enforced");
        assert_eq!(cfg.ports.punctum, 7404);

        // Re-running init without overwrite keeps the user's `enforced` setting intact.
        let rep2 = init_subtexture_home(&paths, &InitOptions::default()).unwrap();
        assert!(!rep2.config_written);
        let cfg2 = GlobalConfig::load_or_default(&paths).unwrap();
        assert_eq!(cfg2.auth_mode, "enforced");

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(paths.secrets_dir())
                .unwrap()
                .permissions()
                .mode()
                & 0o777;
            assert_eq!(mode, 0o700);
        }
    }

    #[test]
    fn ports_config_accepts_hyphenated_toml_aliases() {
        let raw = r#"
[ports]
git-lex = 17880
subtexture-ui = 15173
punctum-ui = 18883
"#;
        let cfg: GlobalConfig = toml::from_str(raw).unwrap();
        assert_eq!(cfg.ports.gitlex, 17880);
        assert_eq!(cfg.ports.subtexture_ui, 15173);
        assert_eq!(cfg.ports.punctum_ui, 18883);
    }

    #[cfg(unix)]
    #[test]
    fn init_repo_with_git_lex_delegates_and_registers_store() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = tempfile::tempdir().unwrap();
        let paths = SubtexturePaths::for_home(tmp.path());
        let repo_dir = tmp.path().join("agents/alice");
        let args_log = tmp.path().join("git-lex-args.txt");
        let stub = tmp.path().join("fake-git-lex.sh");

        let script = format!(
            "#!/bin/sh\nprintf '%s\\n' \"$@\" > \"{}\"\nmkdir -p \"$2\"\nprintf '{{\"ok\":true,\"path\":\"%s\",\"org\":\"alpha\",\"store\":\"alice\",\"kit\":\"soul\",\"kits\":[\"base\",\"soul\"],\"isSoul\":true,\"address\":\"https://subtexture.org/alpha/alice/\"}}\\n' \"$2\"\n",
            args_log.display()
        );
        fs::write(&stub, script).unwrap();
        fs::set_permissions(&stub, fs::Permissions::from_mode(0o755)).unwrap();

        let report = init_repo_with_git_lex(
            &paths,
            &RepoInitOptions {
                dir: repo_dir.clone(),
                kit: None,
                org: Some("alpha".into()),
                store: Some("alice".into()),
                agent_name: Some("alice".into()),
                restart: true,
                home: InitOptions::default(),
            },
            &stub,
        )
        .unwrap();

        assert!(paths.global_config_file().exists());
        assert!(!report.git_lex_skipped);
        assert!(report.store_added);
        assert_eq!(report.total_stores, 1);
        assert_eq!(report.org, "alpha");
        assert_eq!(report.store, "alice");
        assert_eq!(report.kit, "soul");
        assert!(report.is_soul);

        let recorded_args: Vec<String> = fs::read_to_string(&args_log)
            .unwrap()
            .lines()
            .map(str::to_string)
            .collect();
        assert_eq!(
            recorded_args,
            vec![
                "init".to_string(),
                repo_dir.display().to_string(),
                "--kit".to_string(),
                "soul".to_string(),
                "--org".to_string(),
                "alpha".to_string(),
                "--store".to_string(),
                "alice".to_string(),
                "--agent-name".to_string(),
                "alice".to_string(),
                "--yes".to_string(),
                "--json".to_string(),
            ]
        );

        let reg = StoresRegistry::load_or_default(&paths).unwrap();
        assert_eq!(reg.stores.len(), 1);
        assert_eq!(reg.stores[0].path, fs::canonicalize(&repo_dir).unwrap());
    }

    #[cfg(unix)]
    #[test]
    fn init_skips_git_lex_for_existing_repo_and_runs_app_store_add() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = tempfile::tempdir().unwrap();
        let paths = SubtexturePaths::for_home(tmp.path());
        let repo_dir = tmp.path().join("agents/bob");
        fs::create_dir_all(repo_dir.join(".lex")).unwrap();
        fs::write(
            repo_dir.join(".lex/repo.yml"),
            "squad: alpha\nusername: bob\nkit: soul\n",
        )
        .unwrap();

        let pan_log = tmp.path().join("pan-args.txt");
        let fake_pan = tmp.path().join("fake-pan.sh");
        fs::write(
            &fake_pan,
            format!(
                "#!/bin/sh\nprintf '%s\\n' \"$@\" > \"{}\"\nprintf 'added alpha/bob\\n'\n",
                pan_log.display()
            ),
        )
        .unwrap();
        fs::set_permissions(&fake_pan, fs::Permissions::from_mode(0o755)).unwrap();

        let fake_ravel = tmp.path().join("fake-ravel.sh");
        fs::write(
            &fake_ravel,
            "#!/bin/sh\necho 'error: unrecognized subcommand store' >&2\nexit 2\n",
        )
        .unwrap();
        fs::set_permissions(&fake_ravel, fs::Permissions::from_mode(0o755)).unwrap();

        let report = init_repo_with_bins(
            &paths,
            &RepoInitOptions {
                dir: repo_dir.clone(),
                kit: None,
                org: None,
                store: None,
                agent_name: None,
                restart: true,
                home: InitOptions::default(),
            },
            None,
            &[("pan", fake_pan), ("ravel", fake_ravel)],
        )
        .unwrap();

        assert!(report.git_lex_skipped);
        assert!(report.store_added);
        assert_eq!(report.org, "alpha");
        assert_eq!(report.store, "bob");
        assert_eq!(report.kit, "soul");
        assert_eq!(report.app_stores.len(), 2);
        assert_eq!(report.app_stores[0].app, "pan");
        assert_eq!(report.app_stores[0].status, "added");
        assert_eq!(report.app_stores[1].app, "ravel");
        assert_eq!(report.app_stores[1].status, "skipped");

        let pan_args: Vec<String> = fs::read_to_string(&pan_log)
            .unwrap()
            .lines()
            .map(str::to_string)
            .collect();
        assert_eq!(
            pan_args,
            vec![
                "store".to_string(),
                "add".to_string(),
                fs::canonicalize(&repo_dir).unwrap().display().to_string(),
                "--restart".to_string(),
            ]
        );
    }

    #[cfg(unix)]
    #[test]
    fn app_store_passthrough_registers_only_lex_repos() {
        use std::os::unix::fs::PermissionsExt;

        let tmp = tempfile::tempdir().unwrap();
        let paths = SubtexturePaths::for_home(tmp.path());
        let plain_dir = tmp.path().join("corpus");
        fs::create_dir_all(&plain_dir).unwrap();
        let soul_dir = tmp.path().join("agents/carol");
        fs::create_dir_all(soul_dir.join(".lex")).unwrap();
        fs::write(soul_dir.join(".lex/repo.yml"), "squad: alpha\nusername: carol\n").unwrap();

        let fake_pan = tmp.path().join("fake-pan.sh");
        fs::write(&fake_pan, "#!/bin/sh\nexit 0\n").unwrap();
        fs::set_permissions(&fake_pan, fs::Permissions::from_mode(0o755)).unwrap();

        // Plain non-repo folder must NOT be added to stores.toml.
        let plain_args = vec![
            "add".to_string(),
            plain_dir.display().to_string(),
            "--org".to_string(),
            "demo".to_string(),
            "--name".to_string(),
            "corpus".to_string(),
        ];
        let rep_plain =
            run_app_store_passthrough_with_bin(&paths, "pan", &fake_pan, &plain_args).unwrap();
        assert_eq!(rep_plain.exit_code, 0);
        assert!(!rep_plain.store_added);
        assert!(rep_plain.registered_path.is_none());

        // Repo with .lex/repo.yml IS registered in stores.toml.
        let soul_args = vec!["add".to_string(), soul_dir.display().to_string()];
        let rep_soul =
            run_app_store_passthrough_with_bin(&paths, "pan", &fake_pan, &soul_args).unwrap();
        assert_eq!(rep_soul.exit_code, 0);
        assert!(rep_soul.store_added);
        assert_eq!(
            rep_soul.registered_path,
            Some(fs::canonicalize(&soul_dir).unwrap())
        );

        let reg = StoresRegistry::load_or_default(&paths).unwrap();
        assert_eq!(reg.stores.len(), 1);
    }
}
