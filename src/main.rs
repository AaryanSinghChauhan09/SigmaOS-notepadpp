#![forbid(unsafe_code)]
//! sigmaos-notepadpp — launcher for Notepad++ on SigmaOS.

use clap::{Parser, Subcommand};
use std::env;
use std::path::PathBuf;
use std::process::{exit, Command};

const CANDIDATES: &[&str] = &["notepad-plus-plus", "notepadpp", "notepad++"];

#[derive(Parser)]
#[command(
    name = "sigmaos-notepadpp",
    about = "Notepad++ text editor integration for SigmaOS"
)]
struct Cli {
    #[command(subcommand)]
    cmd: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// List candidate applications and which are installed
    List,
    /// Launch Notepad++ (extra args after `--` are passed through)
    Launch,
    /// Show detection status
    Status,
}

fn which(prog: &str) -> Option<PathBuf> {
    for dir in env::split_paths(&env::var_os("PATH")?) {
        let cand = dir.join(prog);
        if cand.is_file() {
            return Some(cand);
        }
    }
    None
}

fn pick() -> Option<PathBuf> {
    CANDIDATES.iter().find_map(|c| which(c))
}

fn main() {
    let cli = Cli::parse();
    match cli.cmd {
        Commands::List => {
            for c in CANDIDATES {
                match which(c) {
                    Some(p) => println!("  = {c} ({})", p.display()),
                    None => println!("  - {c}"),
                }
            }
        }
        Commands::Status => match pick() {
            Some(p) => println!("sigmaos-notepadpp: ready — {}", p.display()),
            None => {
                eprintln!(
                    "sigmaos-notepadpp: Notepad++ not found; install via sigmaos-pm or Flatpak"
                );
                exit(1);
            }
        },
        Commands::Launch => {
            let args: Vec<String> = env::args().skip_while(|a| a != "--").skip(1).collect();
            match pick() {
                Some(p) => match Command::new(&p).args(&args).status() {
                    Ok(s) => exit(s.code().unwrap_or(1)),
                    Err(e) => {
                        eprintln!("sigmaos-notepadpp: failed to launch {}: {e}", p.display());
                        exit(1);
                    }
                },
                None => {
                    eprintln!("sigmaos-notepadpp: Notepad++ not found");
                    exit(1);
                }
            }
        }
    }
}
