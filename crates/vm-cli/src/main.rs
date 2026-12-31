use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};
use vm_core::bundle::{self, RunOptions};
use vm_core::templates::Family;

#[derive(Parser)]
#[command(name = "vm", about = "VectorMaster vector asset generator")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Generate {
        #[arg(long, default_value = "icons")]
        family: String,
        #[arg(long, default_value_t = 50)]
        count: usize,
        #[arg(long, default_value_t = 42)]
        seed: u64,
        #[arg(long, default_value = "out")]
        out: PathBuf,
        #[arg(long, default_value_t = 1000)]
        preview_width: u32,
    },
    Validate {
        path: PathBuf,
    },
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Command::Generate { family, count, seed, out, preview_width } => {
            let Some(family) = Family::parse(&family) else {
                eprintln!("unknown family: {family}");
                return ExitCode::from(2);
            };
            let opts = RunOptions { family, count, seed, out_dir: out, preview_width };
            match bundle::run(&opts) {
                Ok(res) => {
                    println!(
                        "wrote {} assets ({} duplicates skipped) to {}",
                        res.written,
                        res.skipped_duplicates,
                        res.run_dir.display()
                    );
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        Command::Validate { path } => match bundle::validate_dir(&path) {
            Ok((count, failures)) => {
                println!("checked {count} svg files, {} failures", failures.len());
                for f in &failures {
                    eprintln!("{f}");
                }
                if failures.is_empty() {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::FAILURE
                }
            }
            Err(e) => {
                eprintln!("error: {e}");
                ExitCode::FAILURE
            }
        },
    }
}
