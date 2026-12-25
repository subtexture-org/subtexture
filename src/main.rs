use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use subtexture::auth::{run_auth_status, run_auth_verify, run_grant_defaults, set_auth_mode};
use subtexture::config::{
    init_repo_delegated, init_subtexture_home, run_app_store_passthrough, GlobalConfig,
    InitOptions, RepoInitOptions,
};
use subtexture::doctor::run_doctor;
use subtexture::installer::run_install;
use subtexture::registry::StoresRegistry;
use subtexture::services::probe_all_services;
use subtexture::supervisor::{bring_down, bring_up};
use tessera::paths::SubtexturePaths;

#[derive(Parser, Debug)]
#[command(
    name = "subtexture",
    version,
    about = "Subtexture umbrella CLI: configuration, store registry, service supervision, diagnostics, and installation."
)]
struct Cli {
    /// Emit machine-readable JSON output.
    #[arg(long, global = true)]
    json: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Initialize `~/.config/subtexture/` (and optionally create + register a repository at `<DIR>` via `git lex init`).
    Init {
        /// Optional target directory to initialize via `git lex init` and register in `stores.toml`.
        #[arg(value_name = "DIR")]
        dir: Option<PathBuf>,
        /// Kit passed to `git lex init` when `<DIR>` is given (defaults to `soul`).
        #[arg(long)]
        kit: Option<String>,
        /// Organization or squad shortname passed to `git lex init` when `<DIR>` is given.
        #[arg(long)]
        org: Option<String>,
        /// Store or agent shortname passed to `git lex init` when `<DIR>` is given.
        #[arg(long)]
        store: Option<String>,
        /// Agent display name passed to `git lex init` when `<DIR>` is given.
        #[arg(long)]
        agent_name: Option<String>,
        /// Overwrite existing `config.toml` with default values.
        #[arg(long)]
        force: bool,
        /// Import existing repository folders from `~/.lex/repos.json` into `stores.toml`.
        #[arg(long, default_value_t = true)]
        import_legacy: bool,
        /// Set `auth_mode` (`permissive` or `enforced`).
        #[arg(long)]
        auth_mode: Option<String>,
        /// Optional default root directory containing repositories.
        #[arg(long)]
        agents_root: Option<PathBuf>,
        /// Skip passing `--restart` to `<app> store add` when initializing `<DIR>` (by default `--restart` restarts `pand`/`raveld`, which interrupts any running import).
        #[arg(long)]
        no_restart: bool,
    },
    /// Inspect and manage Subtexture authentication mode, default service grants, and security conformance.
    Auth {
        #[command(subcommand)]
        action: AuthCommand,
    },
    /// Check live health, version, latency, and `last2h` throughput across Subtexture services (`<500 ms` probe ceiling).
    Status,
    /// Run toolchain, config, security-mode, store-registry, binary, and live-service diagnostics.
    Doctor,
    /// Start installed Subtexture daemons that are not already running (never restarts running daemons).
    Up {
        /// Start only specific services (e.g. `--only gitlex --only ravel`).
        #[arg(long)]
        only: Vec<String>,
    },
    /// Stop Subtexture daemons managed by `~/.local/state/subtexture/run/*.pid`.
    Down {
        /// Stop only specific services.
        #[arg(long)]
        only: Vec<String>,
    },
    /// Manage the shared repository folder registry (`~/.config/subtexture/stores.toml`).
    Store {
        #[command(subcommand)]
        action: StoreCommand,
    },
    /// Pass through to `pan` store commands and register added folders in `stores.toml`.
    Pan {
        #[command(subcommand)]
        action: AppPassthroughCommand,
    },
    /// Pass through to `ravel` store commands and register added folders in `stores.toml`.
    Ravel {
        #[command(subcommand)]
        action: AppPassthroughCommand,
    },
    /// Install Subtexture Rust components from `subtexture-org` repositories via `cargo install`.
    Install {
        /// Components to install (`git-lex`, `ravel`, `pan`, `horae`, `syrinx`, `punctum`, `copia`). Omit to select all Rust components.
        #[arg(value_name = "COMPONENT")]
        components: Vec<String>,
        /// Print the exact `cargo install` commands without executing them.
        #[arg(long)]
        dry_run: bool,
    },
    /// Show resolved Subtexture configuration, identity, secrets, and state directories.
    Paths,
}

#[derive(Subcommand, Debug)]
enum AppPassthroughCommand {
    /// Forward to `<app> store ...` (registering `<DIR>` in `stores.toml` on `add`).
    Store {
        #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
        args: Vec<String>,
    },
}

#[derive(Subcommand, Debug)]
enum StoreCommand {
    /// List registered repository folders in `stores.toml`.
    List,
    /// Add a repository folder to `stores.toml`.
    Add { path: PathBuf },
    /// Remove a repository folder from `stores.toml`.
    Remove { path: PathBuf },
    /// Import existing repository folders from `~/.lex/repos.json`.
    ImportLegacy,
}

#[derive(Subcommand, Debug)]
enum AuthCommand {
    /// Report resolved `AuthMode`, keyring files, active service grants, and live daemon modes.
    Status,
    /// Set `auth_mode` (`permissive` or `enforced`) atomically in `config.toml`.
    Mode {
        /// Target mode (`permissive` or `enforced`).
        mode: String,
    },
    /// Preview or apply the 5 standard Section 10.2 Subtexture service grants.
    GrantDefaults {
        /// Print the exact `git lex identity grant` commands without executing them.
        #[arg(long)]
        dry_run: bool,
    },
    /// Run the isolated 12-invariant two-squad security conformance suite (and optional `--live` daemon probes).
    Verify {
        /// Also probe running daemons on `127.0.0.1` (`/{app}/health` and `/{app}/whoami` with a bogus token).
        #[arg(long)]
        live: bool,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let paths = SubtexturePaths::from_env().map_err(|e| anyhow::anyhow!(e.to_string()))?;

    match cli.command {
        Commands::Init {
            dir,
            kit,
            org,
            store,
            agent_name,
            force,
            import_legacy,
            auth_mode,
            agents_root,
            no_restart,
        } => {
            let home_opts = InitOptions {
                overwrite_config: force,
                import_legacy_repos: import_legacy,
                auth_mode,
                agents_root,
            };
            if let Some(target_dir) = dir {
                let report = init_repo_delegated(
                    &paths,
                    &RepoInitOptions {
                        dir: target_dir,
                        kit,
                        org,
                        store,
                        agent_name,
                        restart: !no_restart,
                        home: home_opts,
                    },
                )?;
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&report)?);
                } else {
                    println!("Initialized Subtexture repository and host layout:");
                    println!("  repo:     {}", report.path.display());
                    println!("  store:    {}/{} (kit: {})", report.org, report.store, report.kit);
                    if report.git_lex_skipped {
                        println!("  git-lex:  skipped (existing .lex/repo.yml)");
                    }
                    if let Some(ref addr) = report.address {
                        println!("  address:  {addr}");
                    }
                    println!(
                        "  stores:   {} ({} total, {})",
                        report.home.stores_file.display(),
                        report.total_stores,
                        if report.store_added {
                            "newly registered"
                        } else {
                            "already registered"
                        }
                    );
                    for app in &report.app_stores {
                        let detail = app
                            .detail
                            .as_deref()
                            .map(|d| format!(" ({d})"))
                            .unwrap_or_default();
                        println!("  {:<8}  {}{}", format!("{}:", app.app), app.status, detail);
                    }
                    println!("  config:   {}", report.home.config_file.display());
                }
            } else {
                if kit.is_some() || org.is_some() || store.is_some() || agent_name.is_some() {
                    anyhow::bail!(
                        "--kit, --org, --store, and --agent-name require a target <DIR> (e.g. `subtexture init ./my-agent`)"
                    );
                }
                let report = init_subtexture_home(&paths, &home_opts)?;
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&report)?);
                } else {
                    println!("Initialized Subtexture host layout:");
                    println!("  config:   {}", report.config_file.display());
                    println!(
                        "  stores:   {} ({} total, {} imported)",
                        report.stores_file.display(),
                        report.total_stores,
                        report.stores_imported
                    );
                    println!(
                        "  identity: {} ({} file(s) imported)",
                        report.identity_dir.display(),
                        report.identity_files_imported
                    );
                    println!("  secrets:  {} (0700)", report.secrets_dir.display());
                    println!("  state:    {}", report.state_dir.display());
                }
            }
        }
        Commands::Auth { action } => match action {
            AuthCommand::Status => {
                let rep = run_auth_status(&paths).await?;
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&rep)?);
                } else {
                    if rep.overridden_by_env {
                        println!(
                            "auth mode:     {} (SUBTEXTURE_AUTH_MODE overriding config.toml = {})",
                            rep.auth_mode, rep.config_auth_mode
                        );
                    } else if rep.config_file_exists {
                        println!(
                            "auth mode:     {} ({})",
                            rep.auth_mode,
                            rep.config_file.display()
                        );
                    } else {
                        println!("auth mode:     {} (default; config.toml not created yet)", rep.auth_mode);
                    }
                    println!("identity dir:  {}", rep.identity_dir.display());
                    match &rep.owner {
                        Some(o) => println!(
                            "owner.json:    present ({}, genesis={})",
                            o.owner,
                            &o.genesis[..o.genesis.len().min(8)]
                        ),
                        None => println!("owner.json:    absent ({})", rep.owner_file.display()),
                    }
                    if rep.jwks_exists {
                        println!(
                            "jwks.json:     present ({} key(s) in {})",
                            rep.jwks_key_count,
                            rep.jwks_file.display()
                        );
                    } else {
                        println!("jwks.json:     absent ({})", rep.jwks_file.display());
                    }
                    println!(
                        "active grants: {} ({} total record(s))",
                        rep.active_grants.len(),
                        rep.total_grant_records
                    );
                    for g in &rep.active_grants {
                        println!(
                            "  - {:<14} scope=\"{}\" ({}d left)",
                            g.service, g.scope, g.days_remaining
                        );
                    }
                    let running: Vec<_> = rep
                        .daemons
                        .iter()
                        .filter(|d| d.state.is_running())
                        .collect();
                    if running.is_empty() {
                        println!("live daemons:  none running");
                    } else {
                        println!("live daemons:");
                        for d in running {
                            println!(
                                "  - {:<12} :{:<6} {:<24} authMode={}",
                                d.display_name,
                                d.port,
                                d.state.label(),
                                d.reported_auth_mode.as_deref().unwrap_or("-")
                            );
                        }
                    }
                }
            }
            AuthCommand::Mode { mode } => {
                let rep = set_auth_mode(&paths, &mode)?;
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&rep)?);
                } else {
                    println!(
                        "Updated auth_mode in {}: {} -> {}",
                        rep.config_file.display(),
                        rep.previous_mode,
                        rep.auth_mode
                    );
                    for line in &rep.guidance {
                        println!("  * {line}");
                    }
                }
            }
            AuthCommand::GrantDefaults { dry_run } => {
                let rep = run_grant_defaults(&paths, dry_run)?;
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&rep)?);
                } else {
                    if let Some(ref note) = rep.note {
                        println!("{note}");
                    }
                    if let Some(ref repo) = rep.owner_repo {
                        println!("owner repo: {}", repo.display());
                    }
                    for item in &rep.grants {
                        let tag = if item.executed {
                            "[granted]"
                        } else {
                            "[command]"
                        };
                        println!("{tag} {}", item.command);
                    }
                }
            }
            AuthCommand::Verify { live } => {
                let rep = run_auth_verify(&paths, live).await?;
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&rep)?);
                } else {
                    println!(
                        "Synthetic two-squad security conformance ({}/{} passed):",
                        rep.invariants_passed, rep.invariants_total
                    );
                    for inv in &rep.invariants {
                        let tag = if inv.passed { "PASS" } else { "FAIL" };
                        println!(
                            "  [{tag}] {:<34} {:<3} {}",
                            inv.id, inv.actual_status, inv.description
                        );
                    }
                    if rep.live_requested {
                        if rep.live_daemons.is_empty() {
                            println!("\nLive daemon probes (127.0.0.1): no running daemons detected.");
                        } else {
                            println!("\nLive daemon probes (127.0.0.1):");
                            for d in &rep.live_daemons {
                                let tag = if d.passed { "PASS" } else { "FAIL" };
                                println!(
                                    "  [{tag}] {:<12} :{:<6} authMode={:<11} whoami={}",
                                    d.display_name,
                                    d.port,
                                    d.reported_auth_mode.as_deref().unwrap_or("-"),
                                    d.bogus_token_outcome
                                );
                            }
                        }
                    }
                }
                if !rep.ok {
                    std::process::exit(1);
                }
            }
        },
        Commands::Status => {
            let cfg = GlobalConfig::load_or_default(&paths)?;
            let statuses = probe_all_services(&cfg).await;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&statuses)?);
            } else {
                println!(
                    "{:<12} {:<7} {:<40} {:<10} {:<8} LAST2H (OK/FAIL)",
                    "SERVICE", "PORT", "STATE", "VERSION", "LATENCY"
                );
                for st in statuses {
                    let lat = st
                        .latency_ms
                        .map(|m| format!("{m}ms"))
                        .unwrap_or_else(|| "-".to_string());
                    let ver = st.version.as_deref().unwrap_or("-");
                    let last2h = if st.has_last2h {
                        format!(
                            "{}/{}",
                            st.completed_last2h.unwrap_or(0),
                            st.failed_last2h.unwrap_or(0)
                        )
                    } else {
                        "-".to_string()
                    };
                    println!(
                        "{:<12} {:<7} {:<40} {:<10} {:<8} {}",
                        st.display_name,
                        st.port,
                        st.state.label(),
                        ver,
                        lat,
                        last2h
                    );
                }
            }
        }
        Commands::Doctor => {
            let rep = run_doctor(&paths).await;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&rep)?);
            } else {
                for c in &rep.checks {
                    println!(
                        "[{}] {:<10} {:<18} {}",
                        c.level.tag(),
                        c.category,
                        c.name,
                        c.detail
                    );
                }
                println!(
                    "\nSummary: {} ok, {} warning(s), {} failure(s)",
                    rep.ok_count, rep.warn_count, rep.fail_count
                );
            }
            if rep.fail_count > 0 {
                std::process::exit(1);
            }
        }
        Commands::Up { only } => {
            let cfg = GlobalConfig::load_or_default(&paths)?;
            let actions = bring_up(&paths, &cfg, &only).await?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&actions)?);
            } else {
                for a in actions {
                    println!(
                        "{:<12} :{:<6} {:<24} {}",
                        a.daemon_bin,
                        a.port,
                        a.outcome,
                        a.pid.map(|p| format!("pid={p}")).unwrap_or_default()
                    );
                }
            }
        }
        Commands::Down { only } => {
            let cfg = GlobalConfig::load_or_default(&paths)?;
            let actions = bring_down(&paths, &cfg, &only).await?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&actions)?);
            } else {
                for a in actions {
                    println!("{:<12} :{:<6} {}", a.daemon_bin, a.port, a.outcome);
                }
            }
        }
        Commands::Store { action } => {
            let stores_file = paths.stores_registry_file();
            let mut reg = StoresRegistry::load_or_default(&paths)?;
            match action {
                StoreCommand::List => {
                    if cli.json {
                        println!("{}", serde_json::to_string_pretty(&reg)?);
                    } else if reg.stores.is_empty() {
                        println!("No stores registered in {}", stores_file.display());
                    } else {
                        for entry in &reg.stores {
                            println!("{}", entry.path.display());
                        }
                    }
                }
                StoreCommand::Add { path } => {
                    let added = reg.add_path(&path)?;
                    reg.save_atomic(&stores_file)?;
                    if cli.json {
                        println!(
                            "{}",
                            serde_json::json!({ "added": added, "total": reg.stores.len() })
                        );
                    } else if added {
                        println!("Registered store ({} total)", reg.stores.len());
                    } else {
                        println!("Store already registered ({} total)", reg.stores.len());
                    }
                }
                StoreCommand::Remove { path } => {
                    let removed = reg.remove_path(&path);
                    if removed {
                        reg.save_atomic(&stores_file)?;
                    }
                    if cli.json {
                        println!(
                            "{}",
                            serde_json::json!({ "removed": removed, "total": reg.stores.len() })
                        );
                    } else if removed {
                        println!("Removed store ({} remaining)", reg.stores.len());
                    } else {
                        println!("Store was not registered");
                    }
                }
                StoreCommand::ImportLegacy => {
                    let legacy = paths.legacy_repos_json();
                    let imported = if legacy.exists() {
                        reg.import_legacy_repos_json(&legacy)?
                    } else {
                        0
                    };
                    if imported > 0 || !stores_file.exists() {
                        reg.save_atomic(&stores_file)?;
                    }
                    if cli.json {
                        println!(
                            "{}",
                            serde_json::json!({ "imported": imported, "total": reg.stores.len() })
                        );
                    } else {
                        println!(
                            "Imported {} store(s) into {} ({} total)",
                            imported,
                            stores_file.display(),
                            reg.stores.len()
                        );
                    }
                }
            }
        }
        Commands::Pan { action } => match action {
            AppPassthroughCommand::Store { args } => {
                let rep = run_app_store_passthrough(&paths, "pan", &args)?;
                if rep.exit_code != 0 {
                    std::process::exit(rep.exit_code);
                }
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&rep)?);
                } else if let Some(ref p) = rep.registered_path {
                    println!(
                        "stores.toml: {} ({})",
                        p.display(),
                        if rep.store_added {
                            "newly registered"
                        } else {
                            "already registered"
                        }
                    );
                }
            }
        },
        Commands::Ravel { action } => match action {
            AppPassthroughCommand::Store { args } => {
                let rep = run_app_store_passthrough(&paths, "ravel", &args)?;
                if rep.exit_code != 0 {
                    std::process::exit(rep.exit_code);
                }
                if cli.json {
                    println!("{}", serde_json::to_string_pretty(&rep)?);
                } else if let Some(ref p) = rep.registered_path {
                    println!(
                        "stores.toml: {} ({})",
                        p.display(),
                        if rep.store_added {
                            "newly registered"
                        } else {
                            "already registered"
                        }
                    );
                }
            }
        },
        Commands::Install {
            components,
            dry_run,
        } => {
            let plan = run_install(&paths, &components, dry_run)?;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&plan)?);
            } else {
                for item in plan {
                    let prefix = if item.executed {
                        "[installed]"
                    } else {
                        "[dry-run]  "
                    };
                    println!("{prefix} {:<10} {}", item.component, item.command);
                }
            }
        }
        Commands::Paths => {
            let info = serde_json::json!({
                "configDir": paths.subtexture_config_dir(),
                "globalConfigFile": paths.global_config_file(),
                "storesRegistryFile": paths.stores_registry_file(),
                "identityDir": paths.identity_dir(),
                "secretsDir": paths.secrets_dir(),
                "stateDir": paths.subtexture_state_dir(),
                "runDir": paths.run_dir(),
                "logsDir": paths.logs_dir(),
            });
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&info)?);
            } else {
                println!("config dir:   {}", paths.subtexture_config_dir().display());
                println!("config.toml:  {}", paths.global_config_file().display());
                println!("stores.toml:  {}", paths.stores_registry_file().display());
                println!("identity dir: {}", paths.identity_dir().display());
                println!("secrets dir:  {}", paths.secrets_dir().display());
                println!("state dir:    {}", paths.subtexture_state_dir().display());
                println!("run dir:      {}", paths.run_dir().display());
                println!("logs dir:     {}", paths.logs_dir().display());
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_parses_init_delegation_and_auth_subcommands() {
        let zero_init = Cli::try_parse_from(["subtexture", "init"]).unwrap();
        match zero_init.command {
            Commands::Init { dir, .. } => assert!(dir.is_none()),
            other => panic!("unexpected command: {other:?}"),
        }

        let repo_init = Cli::try_parse_from([
            "subtexture",
            "init",
            "./agents/alice",
            "--kit",
            "soul",
            "--org",
            "alpha",
            "--store",
            "alice",
            "--agent-name",
            "alice",
        ])
        .unwrap();
        match repo_init.command {
            Commands::Init {
                dir,
                kit,
                org,
                store,
                agent_name,
                ..
            } => {
                assert_eq!(dir, Some(PathBuf::from("./agents/alice")));
                assert_eq!(kit.as_deref(), Some("soul"));
                assert_eq!(org.as_deref(), Some("alpha"));
                assert_eq!(store.as_deref(), Some("alice"));
                assert_eq!(agent_name.as_deref(), Some("alice"));
            }
            other => panic!("unexpected command: {other:?}"),
        }

        assert!(Cli::try_parse_from(["subtexture", "--json", "auth", "status"]).is_ok());
        assert!(Cli::try_parse_from(["subtexture", "auth", "mode", "enforced"]).is_ok());
        assert!(Cli::try_parse_from(["subtexture", "auth", "grant-defaults", "--dry-run"]).is_ok());
        assert!(Cli::try_parse_from(["subtexture", "auth", "verify", "--live"]).is_ok());
        assert!(Cli::try_parse_from([
            "subtexture",
            "pan",
            "store",
            "add",
            "./corpus",
            "--org",
            "demo",
            "--name",
            "corpus",
            "--restart",
        ])
        .is_ok());
        assert!(Cli::try_parse_from(["subtexture", "ravel", "store", "list"]).is_ok());
    }
}
