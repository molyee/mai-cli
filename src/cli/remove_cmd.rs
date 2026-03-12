use clap::Args;
use crate::storage::{XdgPaths, Registry};
use crate::core::MaiConfig;

#[derive(Debug, Args)]
pub struct RemoveCommand {
    /// Pack to remove (format: name or type/name)
    pub pack: String,

    /// Tool to remove from (uses active tool if not specified)
    #[arg(short, long)]
    pub tool: Option<String>,
}

impl RemoveCommand {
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

        let (pack_name, pack_type) = self.parse_pack()?;

        let registry = Registry::new(&paths);
        
        // Find and remove the pack
        let packs = registry.list_packs(Some(&tool))?;
        let pack_to_remove = packs.iter()
            .find(|p| p.name == pack_name && p.pack_type == pack_type);

        if let Some(pack) = pack_to_remove {
            registry.remove_pack(&tool, pack)?;
            
            // Remove from config
            if let Some(tool_config) = config.tools.get_mut(&tool) {
                tool_config.installed_packs.retain(|p| {
                    p.name != pack_name || p.pack_type != pack_type
                });
            }
            
            let content = toml::to_string_pretty(&config)?;
            std::fs::write(&config_path, content)?;

            println!("✓ Removed: {}/{}", tool, pack_name);
        } else {
            anyhow::bail!("Pack '{}' not found for tool '{}'", pack_name, tool);
        }

        Ok(())
    }

    fn parse_pack(&self) -> anyhow::Result<(String, crate::core::PackType)> {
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
