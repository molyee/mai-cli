use clap::{Parser, Subcommand};

mod check_cmd;
mod completions_cmd;
mod init_cmd;
mod install_cmd;
mod list_cmd;
mod remove_cmd;
mod sync_cmd;
mod update_cmd;
mod use_cmd;

pub use check_cmd::CheckCommand;
pub use completions_cmd::CompletionsCommand;
pub use init_cmd::InitCommand;
pub use install_cmd::InstallCommand;
pub use list_cmd::ListCommand;
pub use remove_cmd::RemoveCommand;
pub use sync_cmd::SyncCommand;
pub use update_cmd::UpdateCommand;
pub use use_cmd::UseCommand;

#[derive(Parser)]
#[command(name = "mai")]
#[command(about = "AI tooling package manager", long_about = None)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Switch active AI tool
    Use(UseCommand),

    /// Install a pack (skill/command/mcp)
    Install(InstallCommand),

    /// List installed packs
    List(ListCommand),

    /// Initialize a new mai project
    Init(InitCommand),

    /// Sync project packs with global registry
    Sync(SyncCommand),

    /// Verify lock file integrity
    Check(CheckCommand),

    /// Remove a pack
    Remove(RemoveCommand),

    /// Update a pack
    Update(UpdateCommand),

    /// Generate shell completions
    Completions(CompletionsCommand),
}
