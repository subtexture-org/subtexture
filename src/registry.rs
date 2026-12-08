//! Shared folder-list store registry (`~/.config/subtexture/stores.toml`).
//!
//! `stores.toml` holds only canonical directory paths. Per-repository identity
//! (`squad`, `username`, kits) remains owned by `.lex/repo.yml` inside each
//! repository so the two files never drift.

use crate::config::write_atomic;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use tessera::paths::SubtexturePaths;

/// One registered repository folder in `stores.toml`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoreEntry {
    pub path: PathBuf,
}

/// Top-level `stores.toml` document.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StoresRegistry {
    #[serde(default)]
    pub stores: Vec<StoreEntry>,
}

#[derive(Deserialize)]
struct LegacyReposFile {
    #[serde(default)]
    repos: Vec<LegacyRepoItem>,
}

#[derive(Deserialize)]
struct LegacyRepoItem {
    path: PathBuf,
}

impl StoresRegistry {
    /// Load `stores.toml` if present, otherwise return an empty registry.
    pub fn load_or_default(paths: &SubtexturePaths) -> Result<Self> {
        let file = paths.stores_registry_file();
        if !file.exists() {
            return Ok(Self::default());
        }
        Self::load_from_file(&file)
    }

    /// Parse `stores.toml` strictly from disk.
    pub fn load_from_file(path: &Path) -> Result<Self> {
        let raw = fs::read_to_string(path)
            .with_context(|| format!("failed reading {}", path.display()))?;
        toml::from_str(&raw).with_context(|| format!("invalid TOML in {}", path.display()))
    }

    /// Write `stores.toml` atomically so file watchers never read a partial write.
    pub fn save_atomic(&self, path: &Path) -> Result<()> {
        let body = toml::to_string_pretty(self).context("failed serializing stores.toml")?;
        write_atomic(path, body.as_bytes())
    }

    /// Register a folder path (canonicalized when it exists on disk). Returns
    /// `true` if newly added, or `false` if already present.
    pub fn add_path(&mut self, dir: &Path) -> Result<bool> {
        let normalized = normalize_store_path(dir)?;
        if self.stores.iter().any(|s| s.path == normalized) {
            return Ok(false);
        }
        self.stores.push(StoreEntry { path: normalized });
        self.stores.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(true)
    }

    /// Remove a folder path from the registry. Returns `true` if removed.
    pub fn remove_path(&mut self, dir: &Path) -> bool {
        let candidate = fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf());
        let before = self.stores.len();
        self.stores
            .retain(|s| s.path != candidate && s.path != dir);
        self.stores.len() < before
    }

    /// Import existing directories from a pre-migration `~/.lex/repos.json`
    /// file, skipping stale entries that no longer exist on disk.
    pub fn import_legacy_repos_json(&mut self, legacy_json: &Path) -> Result<usize> {
        let raw = fs::read_to_string(legacy_json)
            .with_context(|| format!("failed reading {}", legacy_json.display()))?;
        let parsed: LegacyReposFile = serde_json::from_str(&raw)
            .with_context(|| format!("invalid JSON in {}", legacy_json.display()))?;
        let mut added = 0usize;
        for item in parsed.repos {
            if item.path.is_dir() && self.add_path(&item.path)? {
                added += 1;
            }
        }
        Ok(added)
    }
}

fn normalize_store_path(dir: &Path) -> Result<PathBuf> {
    if !dir.exists() {
        anyhow::bail!("store directory does not exist: {}", dir.display());
    }
    if !dir.is_dir() {
        anyhow::bail!("store path is not a directory: {}", dir.display());
    }
    fs::canonicalize(dir).with_context(|| format!("failed canonicalizing {}", dir.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_remove_and_legacy_import_deduplicate_cleanly() {
        let tmp = tempfile::tempdir().unwrap();
        let store_a = tmp.path().join("alpha");
        let store_b = tmp.path().join("beta");
        let missing = tmp.path().join("gone");
        fs::create_dir_all(&store_a).unwrap();
        fs::create_dir_all(&store_b).unwrap();

        let legacy_file = tmp.path().join("repos.json");
        let legacy_body = serde_json::json!({
            "repos": [
                { "path": store_b, "genesis": "0000" },
                { "path": missing, "genesis": "1111" }
            ]
        });
        fs::write(&legacy_file, serde_json::to_vec(&legacy_body).unwrap()).unwrap();

        let mut reg = StoresRegistry::default();
        assert!(reg.add_path(&store_a).unwrap());
        assert!(!reg.add_path(&store_a).unwrap());
        assert_eq!(reg.import_legacy_repos_json(&legacy_file).unwrap(), 1);
        assert_eq!(reg.stores.len(), 2);

        let toml_file = tmp.path().join("stores.toml");
        reg.save_atomic(&toml_file).unwrap();

        let mut reloaded = StoresRegistry::load_from_file(&toml_file).unwrap();
        assert_eq!(reloaded.stores.len(), 2);
        assert!(reloaded.remove_path(&store_a));
        assert_eq!(reloaded.stores.len(), 1);
    }
}
