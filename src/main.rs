use sigmaos_update_manager::{UpdateManager, UpdateStrategy, UpdateState};
use std::path::PathBuf;
use std::process;

fn state_path() -> PathBuf {
    dirs::state_dir()
        .map(|p| p.join("sigmaos/update-manager.json"))
        .unwrap_or_else(|| PathBuf::from("/var/lib/sigmaos/update-manager.json"))
}

fn parse_strategy(s: &str) -> UpdateStrategy {
    match s {
        "full" => UpdateStrategy::Full,
        "security" => UpdateStrategy::Security,
        "kernel" => UpdateStrategy::KernelOnly,
        "packages" => UpdateStrategy::PackagesOnly,
        _ => UpdateStrategy::Full,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <command> [args]", args[0]);
        eprintln!("Commands:");
        eprintln!("  start <strategy>           Start update (full/security/kernel/packages)");
        eprintln!("  status                     Show current state");
        eprintln!("  history                    Show update history");
        eprintln!("  latest                     Show latest update");
        eprintln!("  auto-update [true|false]    Enable/disable auto-update");
        eprintln!("  auto-schedule <cron>        Set auto-update schedule");
        eprintln!("  path                       Show state path");
        process::exit(1);
    }

    let mut mgr = UpdateManager::new(state_path())?;

    match args[1].as_str() {
        "start" => {
            if args.len() < 3 {
                eprintln!("Usage: {} start <strategy>", args[0]);
                process::exit(1);
            }
            let strategy = parse_strategy(&args[2]);
            let id = mgr.start_update(strategy)?;
            mgr.save()?;
            println!("Update started: {}", id);
        }
        "status" => {
            println!("Current state: {:?}", mgr.state);
        }
        "history" => {
            println!("Update history:");
            for r in mgr.history() {
                println!("  {} - {:?} - {:?}", r.id, r.strategy, r.state);
            }
        }
        "latest" => {
            match mgr.latest_update() {
                Some(r) => println!("Latest: {} - {:?} - {:?}", r.id, r.strategy, r.state),
                None => println!("No updates recorded"),
            }
        }
        "auto-update" => {
            let enabled = args.get(2).map(|s| s == "true").unwrap_or(true);
            mgr.set_auto_update(enabled);
            mgr.save()?;
            println!("Auto-update: {}", enabled);
        }
        "auto-schedule" => {
            if args.len() < 3 {
                eprintln!("Usage: {} auto-schedule <cron>", args[0]);
                process::exit(1);
            }
            mgr.set_auto_schedule(args[2].clone());
            mgr.save()?;
            println!("Auto-schedule set");
        }
        "path" => println!("{}", state_path().display()),
        _ => {
            eprintln!("Unknown command: {}", args[1]);
            process::exit(1);
        }
    }
    Ok(())
}
