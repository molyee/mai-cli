mod cli;
mod core;
mod storage;
mod error;

use clap::Parser;
use cli::{Cli, Commands};
use storage::{XdgPaths, ensure_dirs};

fn main() -> anyhow::Result<()> {
    env_logger::init();

    let paths = XdgPaths::new();
    ensure_dirs(&paths)?;

    let cli = Cli::parse();

    match cli.command {
        Commands::Use(cmd) => cmd.run(),
        Commands::Install(cmd) => cmd.run(),
        Commands::List(cmd) => cmd.run(),
        Commands::Project(cmd) => cmd.run(),
        Commands::Remove(cmd) => cmd.run(),
        Commands::Update(cmd) => cmd.run(),
        Commands::Completions(cmd) => cmd.run(),
    }
}
