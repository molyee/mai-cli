mod cli;
mod core;
mod error;
mod storage;

use clap::Parser;
use cli::{Cli, Commands};
use error::Result;
use storage::{XdgPaths, ensure_dirs};

fn main() -> Result<()> {
    env_logger::init();

    let paths = XdgPaths::new();
    ensure_dirs(&paths)?;

    let cli = Cli::parse();

    match cli.command {
        Commands::Use(cmd) => cmd.run(),
        Commands::Install(cmd) => cmd.run(),
        Commands::List(cmd) => cmd.run(),
        Commands::Init(cmd) => cmd.run(),
        Commands::Sync(cmd) => cmd.run(),
        Commands::Check(cmd) => cmd.run(),
        Commands::Remove(cmd) => cmd.run(),
        Commands::Update(cmd) => cmd.run(),
        Commands::Completions(cmd) => cmd.run(),
    }
}
