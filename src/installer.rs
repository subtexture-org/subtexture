//! Component installer (`subtexture install`) building Rust stack tools from
//! `https://github.com/subtexture-org/<repo>.git`.

use crate::services::{find_service, SERVICE_CATALOG};
use crate::supervisor::resolve_binary;
use anyhow::{Context, Result};
use serde::Serialize;
use std::process::Command;
use tessera::paths::SubtexturePaths;

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InstallPlanItem {
    pub component: String,
    pub git_url: String,
    pub command: String,
    pub executed: bool,
    pub ok: bool,
}

/// Default standalone-and-stack Rust components installed when no explicit list is passed.
pub fn default_install_components() -> Vec<String> {
    SERVICE_CATALOG
        .iter()
        .filter(|s| s.rust_installable)
        .map(|s| s.display_name.to_string())
        .collect()
}

/// Build an install plan and optionally execute `cargo install --git ... --locked`.
pub fn run_install(
    paths: &SubtexturePaths,
    components: &[String],
    dry_run: bool,
) -> Result<Vec<InstallPlanItem>> {
    let selected = if components.is_empty() {
        default_install_components()
    } else {
        components.to_vec()
    };

    let cargo_bin = if dry_run {
        resolve_binary(paths, "cargo").unwrap_or_else(|| "cargo".into())
    } else {
        resolve_binary(paths, "cargo")
            .context("`cargo` not found in PATH; install Rust via https://rustup.rs first")?
    };

    let mut items = Vec::with_capacity(selected.len());
    for name in &selected {
        let spec = find_service(name).with_context(|| {
            format!(
                "unknown component '{}'; available Rust components: {}",
                name,
                default_install_components().join(", ")
            )
        })?;
        if !spec.rust_installable {
            anyhow::bail!(
                "component '{}' is not a Rust cargo package; see https://github.com/subtexture-org/{} for setup",
                spec.display_name,
                spec.repo_name
            );
        }

        let git_url = format!("https://github.com/subtexture-org/{}.git", spec.repo_name);
        let cmd_display = format!(
            "{} install --git {} --locked",
            cargo_bin.display(),
            git_url
        );

        if dry_run {
            items.push(InstallPlanItem {
                component: spec.display_name.to_string(),
                git_url,
                command: cmd_display,
                executed: false,
                ok: true,
            });
            continue;
        }

        let status = Command::new(&cargo_bin)
            .args(["install", "--git", &git_url, "--locked"])
            .status()
            .with_context(|| format!("failed running cargo install for {}", spec.display_name))?;

        items.push(InstallPlanItem {
            component: spec.display_name.to_string(),
            git_url,
            command: cmd_display,
            executed: true,
            ok: status.success(),
        });
        if !status.success() {
            anyhow::bail!("installation failed for component '{}'", spec.display_name);
        }
    }
    Ok(items)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dry_run_builds_clean_cargo_commands() {
        let tmp = tempfile::tempdir().unwrap();
        let paths = SubtexturePaths::for_home(tmp.path());
        let plan = run_install(
            &paths,
            &["git-lex".to_string(), "punctum".to_string()],
            true,
        )
        .unwrap();
        assert_eq!(plan.len(), 2);
        assert!(!plan[0].executed);
        assert_eq!(plan[0].git_url, "https://github.com/subtexture-org/git-lex.git");
        assert_eq!(plan[1].git_url, "https://github.com/subtexture-org/punctum.git");
    }
}
