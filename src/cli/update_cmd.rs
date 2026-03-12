use clap::Args;
use crate::storage::{XdgPaths, Registry};
use crate::core::{Pack, MaiConfig, Version};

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
}

impl UpdateCommand {
    pub fn run(&self) -> anyhow::Result<()> {
        let paths = XdgPaths::new();
        let config_path = paths.config_file();

        let mut config = if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)?;
            toml::from_str::<MaiConfig>(&content).unwrap_or_default()
        } else {
            MaiConfig::new()
        };

        let tool = self.tool.clone()
            .or_else(|| config.active_tool().map(String::from))
            .unwrap_or_else(|| "default".to_string());

        let (pack_name, target_version, pack_type) = self.parse_pack()?;

        let registry = Registry::new(&paths);
        
        // Find the current pack
        let packs = registry.list_packs(Some(&tool))?;
        let current_pack = packs.iter()
            .find(|p| p.name == pack_name && p.pack_type == pack_type);

        let current_pack = match current_pack {
            Some(p) => p,
            None => anyhow::bail!("Pack '{}' not found for tool '{}'. Use 'mai install' first.", pack_name, tool),
        };

        // Determine target version
        let target_version = if self.latest {
            // For now, just bump patch version as a placeholder
            // In Phase 3, this would query a registry
            Version::new(current_pack.version.major, current_pack.version.minor, current_pack.version.patch + 1)
        } else {
            target_version.unwrap_or_else(|| {
                Version::new(current_pack.version.major, current_pack.version.minor, current_pack.version.patch + 1)
            })
        };

        // Remove old version
        registry.remove_pack(&tool, current_pack)?;

        // Install new version
        let new_pack = Pack::new(&pack_name, pack_type, target_version.clone()).with_tool(&tool);
        registry.install_pack(&tool, &new_pack)?;

        // Update config
        if let Some(tool_config) = config.tools.get_mut(&tool) {
            tool_config.installed_packs.retain(|p| {
                p.name != pack_name || p.pack_type != pack_type
            });
            tool_config.installed_packs.push(new_pack.clone());
        }

        let content = toml::to_string_pretty(&config)?;
        std::fs::write(&config_path, content)?;

        println!("✓ Updated: {} -> {}", current_pack.version, target_version.clone());
        Ok(())
    }

    fn parse_pack(&self) -> anyhow::Result<(String, Option<Version>, crate::core::PackType)> {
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
            Some(Version::parse(v).map_err(|e| anyhow::anyhow!("Invalid version: {}", e))?)
        } else {
            None
        };

        Ok((name, version, pack_type))
    }
}
