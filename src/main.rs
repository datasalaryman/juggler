mod build;
mod package;

use clap::{CommandFactory, Parser, Subcommand};
use std::{path::PathBuf, process::ExitCode};

#[derive(Parser)]
#[command(version)]
struct Cli {
    /// Cargo package or workspace manifest
    #[arg(long, global = true, default_value = "Cargo.toml")]
    manifest_path: PathBuf,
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
            sbf_out_dir,
            dry_run,
        }) => match build::run(cli.manifest_path, cli.package_path, sbf_out_dir, dry_run) {
            Ok(code) => return Ok(code),
            Err(error) => {
                eprintln!("error: {error:#}");
                return Ok(ExitCode::FAILURE);
            }
        },
        Some(Command::Dev) => dev(),
        None => Cli::command().print_help()?,
    }
    Ok(ExitCode::SUCCESS)
}

fn dev() {
    println!("TODO: Start development mode");
}
