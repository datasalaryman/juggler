use clap::{CommandFactory, Parser, Subcommand};

#[derive(Parser)]
#[command(version)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Build the project (placeholder)
    Build,
    /// Start development mode (placeholder)
    Dev,
}

fn main() -> std::io::Result<()> {
    match Cli::parse().command {
        Some(Command::Build) => build(),
        Some(Command::Dev) => dev(),
        None => Cli::command().print_help()?,
    }
    Ok(())
}

fn build() {
    println!("TODO: Build the project");
}

fn dev() {
    println!("TODO: Start development mode");
}
