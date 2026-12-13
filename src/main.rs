mod build;
mod package;

use clap::{CommandFactory, Parser, Subcommand};
use std::{path::PathBuf, process::ExitCode};

#[derive(Parser)]
#[command(version)]
struct Cli {
    /// Override Cargo.toml discovery (project root, then program/)
    #[arg(long, global = true)]
    manifest_path: Option<PathBuf>,
    /// JavaScript package manifest containing scripts.build
    #[arg(long, global = true, default_value = "package.json")]
    package_path: PathBuf,
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Build workspace programs and run the JavaScript build script
    Build {
        /// Project directory containing package.json and the Solana program
        #[arg(default_value = ".")]
        directory: PathBuf,
        /// Comma-separated program names from --dry-run (default: all)
        #[arg(long, value_delimiter = ',')]
        programs: Vec<String>,
        /// Directory for program executables and keypairs
        #[arg(long)]
        sbf_out_dir: Option<PathBuf>,
        /// Validate and print the build plan without running either build
        #[arg(long)]
        dry_run: bool,
    },
    /// Start development mode (placeholder)
    Dev,
}

fn main() -> std::io::Result<ExitCode> {
    let cli = Cli::parse();
    match cli.command {
        Some(Command::Build {
            directory,
            programs,
            sbf_out_dir,
            dry_run,
        }) => {
            let manifest = match cli.manifest_path {
                Some(path) => directory.join(path),
                None => {
                    let root = directory.join("Cargo.toml");
                    let program = directory.join("program/Cargo.toml");
                    if root.is_file() {
                        root
                    } else if program.is_file() {
                        program
                    } else {
                        eprintln!(
                            "error: neither {} nor {} is available; use --manifest-path to select one",
                            root.display(),
                            program.display()
                        );
                        return Ok(ExitCode::FAILURE);
                    }
                }
            };
            match build::run(
                manifest,
                directory.join(cli.package_path),
                &programs,
                sbf_out_dir,
                dry_run,
            ) {
                Ok(code) => return Ok(code),
                Err(error) => {
                    eprintln!("error: {error:#}");
                    return Ok(ExitCode::FAILURE);
                }
            }
        }
        Some(Command::Dev) => dev(),
        None => Cli::command().print_help()?,
    }
    Ok(ExitCode::SUCCESS)
}

fn dev() {
    println!("TODO: Start development mode");
}
