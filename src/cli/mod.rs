use clap::{Parser, Subcommand};

mod use_cmd;
mod install_cmd;
mod list_cmd;
mod project_cmd;
mod remove_cmd;
mod update_cmd;
mod completions_cmd;

pub use use_cmd::UseCommand;
pub use install_cmd::InstallCommand;
pub use list_cmd::ListCommand;
pub use project_cmd::ProjectCommand;
pub use remove_cmd::RemoveCommand;
pub use update_cmd::UpdateCommand;
pub use completions_cmd::CompletionsCommand;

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

    /// Project management
    Project(ProjectCommand),

    /// Remove a pack
    Remove(RemoveCommand),

    /// Update a pack
    Update(UpdateCommand),

    /// Generate shell completions
    Completions(CompletionsCommand),
}
