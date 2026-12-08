//! Global Subtexture TOML configuration (`~/.config/subtexture/config.toml`)
//! and host directory initialization (`subtexture init`).

use crate::registry::StoresRegistry;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use tessera::paths::SubtexturePaths;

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
            gitlex: 7880,
            ravel: 7881,
            pan: 7401,
            syrinx: 7405,
            punctum: 7406,
            horae: 1220,
            iris: 1215,
            arke: 1216,
            copia: 8882,
            subtexture_ui: 8880,
            punctum_ui: 8883,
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
    /// Shared service ports.
    pub ports: PortsConfig,
}

impl Default for GlobalConfig {
    fn default() -> Self {
        Self {
            auth_mode: "permissive".to_string(),
            bind_host: DEFAULT_BIND_HOST.to_string(),
            agents_root: None,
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
    match mode {
        "permissive" | "enforced" => Ok(()),
        other => anyhow::bail!(
            "invalid auth_mode '{}': expected 'permissive' or 'enforced'",
            other
        ),
    }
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
        assert_eq!(cfg.ports.punctum, 7406);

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
}
