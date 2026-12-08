use anyhow::Result;
use clap::{Parser, Subcommand};
use std::path::PathBuf;
use subtexture::config::{init_subtexture_home, GlobalConfig, InitOptions};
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
    /// Initialize `~/.config/subtexture/` (`config.toml`, `stores.toml`, `0700` `secrets/` & `identity/`) and `~/.local/state/subtexture/`.
    Init {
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
    /// Install Subtexture Rust components from `repolex-ai` repositories via `cargo install`.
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

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let paths = SubtexturePaths::from_env().map_err(|e| anyhow::anyhow!(e.to_string()))?;

    match cli.command {
        Commands::Init {
            force,
            import_legacy,
            auth_mode,
            agents_root,
        } => {
            let report = init_subtexture_home(
                &paths,
                &InitOptions {
                    overwrite_config: force,
                    import_legacy_repos: import_legacy,
                    auth_mode,
                    agents_root,
                },
            )?;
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
        Commands::Status => {
            let cfg = GlobalConfig::load_or_default(&paths)?;
            let statuses = probe_all_services(&cfg).await;
            if cli.json {
                println!("{}", serde_json::to_string_pretty(&statuses)?);
            } else {
                println!(
                    "{:<12} {:<7} {:<40} {:<10} {:<8} {}",
                    "SERVICE", "PORT", "STATE", "VERSION", "LATENCY", "LAST2H (OK/FAIL)"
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
