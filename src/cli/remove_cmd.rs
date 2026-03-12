use crate::core::{InstallScope, MaiConfig};
use crate::error::{Error, Result};
use crate::storage::{Registry, XdgPaths};
use clap::Args;

#[derive(Debug, Args)]
pub struct RemoveCommand {
    /// Pack to remove (format: name or type/name)
    pub pack: String,

    /// Tool to remove from (uses active tool if not specified)
    #[arg(short, long)]
    pub tool: Option<String>,

    /// Remove from global installation (user-wide) instead of local (project-specific)
    #[arg(short = 'g', long, default_value = "false")]
    pub global: bool,
}

impl RemoveCommand {
    pub fn run(&self) -> Result<()> {
        let scope = if self.global {
            InstallScope::Global
        } else {
            InstallScope::Local
        };

        // Determine paths based on scope
        let paths = if scope == InstallScope::Global {
            XdgPaths::new()
        } else {
            // For local installation, find project root
            let project_root = find_project_root()?;
            XdgPaths::local(&project_root)
        };

        let config_path = paths.config_file();

        let mut config = if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)?;
            toml::from_str::<MaiConfig>(&content).unwrap_or_default()
        } else {
            MaiConfig::new()
        };

        let tool = self
            .tool
            .clone()
            .or_else(|| config.active_tool().map(String::from))
            .unwrap_or_else(|| "default".to_string());

        let (pack_name, pack_type) = self.parse_pack()?;

        let registry = Registry::new(&paths);

        // Find the pack with the specified scope
        let pack_to_remove = registry
            .find_pack(&tool, &pack_name, pack_type)
            .filter(|p| p.scope == scope);

        if let Some(pack) = pack_to_remove {
            registry.remove_pack(&tool, &pack)?;

            // Remove from config
            if let Some(tool_config) = config.tools.get_mut(&tool) {
                tool_config.installed_packs.retain(|p| {
                    !(p.name == pack_name && p.pack_type == pack_type && p.scope == scope)
                });
            }

            let content = toml::to_string_pretty(&config)?;
            std::fs::write(&config_path, content)?;

            println!("✓ Removed: {}/{} ({})", tool, pack_name, scope);
        } else {
            return Err(Error::pack_not_found(format!(
                "Pack '{}' not found for tool '{}' in {} scope",
                pack_name, tool, scope
            )));
        }

        Ok(())
    }

    fn parse_pack(&self) -> Result<(String, crate::core::PackType)> {
        let (pack_type, name) = if let Some((t, n)) = self.pack.split_once('/') {
            let pack_type = match t.to_lowercase().as_str() {
                "skill" => crate::core::PackType::Skill,
                "command" => crate::core::PackType::Command,
                "mcp" => crate::core::PackType::Mcp,
                _ => crate::core::PackType::Skill,
            };
            (pack_type, n.to_string())
        } else {
            (crate::core::PackType::Skill, self.pack.to_string())
        };

        Ok((name, pack_type))
    }
}

/// Find the project root directory (directory containing mai.toml or .git)
fn find_project_root() -> Result<std::path::PathBuf> {
    let current = std::env::current_dir()?;

    let mut current = current.as_path();
    while let Some(parent) = current.parent() {
        if current.join("mai.toml").exists() || current.join(".git").exists() {
            return Ok(current.to_path_buf());
        }
        current = parent;
    }

    // If no project root found, use current directory
    Ok(std::env::current_dir()?)
}
