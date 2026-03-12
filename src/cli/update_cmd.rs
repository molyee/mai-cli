use crate::core::{InstallScope, MaiConfig, Pack, Version};
use crate::error::{Error, Result};
use crate::storage::{Registry, XdgPaths};
use clap::Args;

#[derive(Debug, Args)]
pub struct UpdateCommand {
    /// Pack to update (format: name[@version] or type/name[@version])
    pub pack: String,

    /// Tool to update for (uses active tool if not specified)
    #[arg(short, long)]
    pub tool: Option<String>,

    /// Update to latest version
    #[arg(long)]
    pub latest: bool,

    /// Update global installation (user-wide) instead of local (project-specific)
    #[arg(short = 'g', long, default_value = "false")]
    pub global: bool,
}

impl UpdateCommand {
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

        let (pack_name, target_version, pack_type) = self.parse_pack()?;

        let registry = Registry::new(&paths);

        // Find the current pack with the specified scope
        let current_pack = registry
            .find_pack(&tool, &pack_name, pack_type)
            .filter(|p| p.scope == scope);

        let current_pack = match current_pack {
            Some(p) => p,
            None => {
                return Err(Error::pack_not_found(format!(
                    "Pack '{}' not found for tool '{}' in {} scope. Use 'mai install' first.",
                    pack_name, tool, scope
                )));
            }
        };

        // Determine target version
        let target_version = if self.latest {
            // For now, just bump patch version as a placeholder
            // In Phase 3, this would query a registry
            Version::new(
                current_pack.version.major,
                current_pack.version.minor,
                current_pack.version.patch + 1,
            )
        } else {
            target_version.unwrap_or_else(|| {
                Version::new(
                    current_pack.version.major,
                    current_pack.version.minor,
                    current_pack.version.patch + 1,
                )
            })
        };

        // Remove old version
        registry.remove_pack(&tool, &current_pack)?;

        // Install new version
        let new_pack = Pack::new(&pack_name, pack_type, target_version.clone())
            .with_tool(&tool)
            .with_scope(scope);
        registry.install_pack(&tool, &new_pack)?;

        // Update config
        if let Some(tool_config) = config.tools.get_mut(&tool) {
            tool_config
                .installed_packs
                .retain(|p| !(p.name == pack_name && p.pack_type == pack_type && p.scope == scope));
            tool_config.installed_packs.push(new_pack.clone());
        }

        let content = toml::to_string_pretty(&config)?;
        std::fs::write(&config_path, content)?;

        println!(
            "✓ Updated: {} -> {} ({})",
            current_pack.version, target_version, scope
        );
        Ok(())
    }

    fn parse_pack(&self) -> Result<(String, Option<Version>, crate::core::PackType)> {
        let mut parts = self.pack.splitn(2, '@');
        let name_part = parts.next().unwrap();
        let version_str = parts.next();

        let (pack_type, name) = if let Some((t, n)) = name_part.split_once('/') {
            let pack_type = match t.to_lowercase().as_str() {
                "skill" => crate::core::PackType::Skill,
                "command" => crate::core::PackType::Command,
                "mcp" => crate::core::PackType::Mcp,
                _ => crate::core::PackType::Skill,
            };
            (pack_type, n.to_string())
        } else {
            (crate::core::PackType::Skill, name_part.to_string())
        };

        let version = if let Some(v) = version_str {
            Some(
                Version::parse(v)
                    .map_err(|e| Error::version_error(format!("Invalid version: {}", e)))?,
            )
        } else {
            None
        };

        Ok((name, version, pack_type))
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
