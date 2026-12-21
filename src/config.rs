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
    pub home: InitOptions,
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
/// host directories, delegates repository creation to `git lex init`, and registers
/// the resulting repository path in `stores.toml`.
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
    pub store_added: bool,
    pub total_stores: usize,
}

/// Ensure `init_subtexture_home` has run, delegate repository initialization to
/// `git lex init <dir> --kit <kit_default_soul> [--org ...] [--store ...] [--agent-name ...] --yes --json`,
/// parse the JSON output, and register the created path in `stores.toml`.
pub fn init_repo_delegated(
    paths: &SubtexturePaths,
    opts: &RepoInitOptions,
) -> Result<DelegatedInitReport> {
    let git_lex_bin = resolve_binary(paths, "git-lex").context(
        "`git-lex` binary not found in PATH or ~/.cargo/bin (run `subtexture install git-lex` first)",
    )?;
    init_repo_with_git_lex(paths, opts, &git_lex_bin)
}

/// Variant of [`init_repo_delegated`] accepting an explicit `git-lex` binary path.
pub fn init_repo_with_git_lex(
    paths: &SubtexturePaths,
    opts: &RepoInitOptions,
    git_lex_bin: &Path,
) -> Result<DelegatedInitReport> {
    let mut home = init_subtexture_home(paths, &opts.home)?;
    let kit = opts
        .kit
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(DEFAULT_INIT_KIT);

    let mut cmd = Command::new(git_lex_bin);
    cmd.arg("init")
        .arg(&opts.dir)
        .arg("--kit")
        .arg(kit);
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

    let raw_path = parsed.path.unwrap_or_else(|| opts.dir.clone());
    let stores_file = paths.stores_registry_file();
    let mut registry = StoresRegistry::load_or_default(paths)?;
    let store_added = registry.add_path(&raw_path)?;
    registry.save_atomic(&stores_file)?;

    let canonical_path = fs::canonicalize(&raw_path).unwrap_or(raw_path);
    let total_stores = registry.stores.len();
    home.total_stores = total_stores;

    Ok(DelegatedInitReport {
        home,
        path: canonical_path,
        org: parsed.org.unwrap_or_default(),
        store: parsed.store.unwrap_or_default(),
        kit: parsed.kit.unwrap_or_else(|| kit.to_string()),
        kits: parsed.kits,
        is_soul: parsed.is_soul,
        address: parsed.address,
        store_added,
        total_stores,
    })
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
                home: InitOptions::default(),
            },
            &stub,
        )
        .unwrap();

        assert!(paths.global_config_file().exists());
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
}
