//! sigma-efi — SigmaOS EFI boot entry manager CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_efi_boot::BootManager`. State persists as JSON
//! under `$XDG_STATE_HOME/sigmaos/efi-boot.json`.
//! The library enforces that the active entry cannot be removed first.

use sigmaos_efi_boot::{BootEntry, BootManager};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;

fn state_path() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos/efi-boot.json")
}

fn load() -> BootManager {
    if let Ok(text) = fs::read_to_string(state_path()) {
        if let Ok(m) = serde_json::from_str::<BootManager>(&text) {
            return m;
        }
    }
    BootManager::new()
}

fn save(mgr: &BootManager) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let text = serde_json::to_string_pretty(mgr).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn usage() -> ! {
    eprintln!("usage: sigma-efi <command> [args]");
    eprintln!("commands:");
    eprintln!("  add <label> <path> [cmdline...]    add a boot entry");
    eprintln!("  remove <label>                     remove a boot entry");
    eprintln!("  active <label>                     set the active boot entry");
    eprintln!("  list                               list all entries");
    eprintln!("  status                             active entry + count");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut mgr = load();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "add" => {
                if args.len() < 3 {
                    return Err("usage: sigma-efi add <label> <path> [cmdline...]".into());
                }
                let entry = BootEntry {
                    label: args[1].clone(),
                    path: PathBuf::from(&args[2]),
                    cmdline: args[3..].join(" "),
                };
                mgr.add_entry(entry).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("added boot entry '{}'", args[1]);
            }
            "remove" => {
                if args.len() != 2 {
                    return Err("usage: sigma-efi remove <label>".into());
                }
                mgr.remove_entry(&args[1]).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("removed boot entry '{}'", args[1]);
            }
            "active" => {
                if args.len() != 2 {
                    return Err("usage: sigma-efi active <label>".into());
                }
                mgr.set_active(&args[1]).map_err(|e| e.to_string())?;
                save(&mgr)?;
                println!("active boot entry is now '{}'", args[1]);
            }
            "list" => {
                for e in mgr.entries() {
                    let marker =
                        if mgr.active_entry().map(|a| a.label.as_str()) == Some(e.label.as_str()) {
                            "*"
                        } else {
                            " "
                        };
                    println!(
                        "{} {} -> {} [{}]",
                        marker,
                        e.label,
                        e.path.display(),
                        e.cmdline
                    );
                }
                if mgr.entry_count() == 0 {
                    println!("(empty)");
                }
            }
            "status" => {
                println!("entries: {}", mgr.entry_count());
                match mgr.active_entry() {
                    Some(e) => println!("active: {} ({})", e.label, e.path.display()),
                    None => println!("active: (none)"),
                }
                println!("state: {}", state_path().display());
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigma-efi: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
