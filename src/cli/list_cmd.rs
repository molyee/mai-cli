use clap::Args;
use crate::storage::{XdgPaths, Registry};
use crate::core::MaiConfig;

#[derive(Debug, Args)]
pub struct ListCommand {
    /// Filter by tool name
    #[arg(short, long)]
    pub tool: Option<String>,
    
    /// List all tools
    #[arg(short, long)]
    pub all: bool,
}

impl ListCommand {
    pub fn run(&self) -> anyhow::Result<()> {
        let paths = XdgPaths::new();
        let registry = Registry::new(&paths);
        
        if let Some(ref tool) = self.tool {
            self.list_tool_packs(&registry, tool)?;
        } else if self.all {
            self.list_all(&registry)?;
        } else {
            self.list_active(&paths, &registry)?;
        }
        
        Ok(())
    }

    fn list_active(&self, paths: &XdgPaths, registry: &Registry) -> anyhow::Result<()> {
        let config_path = paths.config_file();
        let config = if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)?;
            toml::from_str::<MaiConfig>(&content).unwrap_or_default()
        } else {
            MaiConfig::new()
        };

        match config.active_tool() {
            Some(tool) => {
                println!("Active tool: {}", tool);
                self.list_tool_packs(registry, tool)?;
            }
            None => {
                println!("No active tool. Use 'mai use <tool>' to set one.");
            }
        }
        Ok(())
    }

    fn list_tool_packs(&self, registry: &Registry, tool: &str) -> anyhow::Result<()> {
        let packs = registry.list_packs(Some(tool))?;
        if packs.is_empty() {
            println!("No packs installed for tool: {}", tool);
        } else {
            println!("Packs for {}:", tool);
            for pack in packs {
                let metadata_info = pack.metadata.description.as_ref()
                    .map(|d| format!(" - {}", d))
                    .unwrap_or_default();
                println!("  {} {} ({}){}", pack.name, pack.version, pack.pack_type, metadata_info);
            }
        }
        Ok(())
    }

    fn list_all(&self, registry: &Registry) -> anyhow::Result<()> {
        let packs = registry.list_packs(None)?;
        if packs.is_empty() {
            println!("No packs installed.");
        } else {
            println!("Installed packs:");
            for pack in packs {
                let metadata_info = pack.metadata.description.as_ref()
                    .map(|d| format!(" - {}", d))
                    .unwrap_or_default();
                println!("  {} {}{}", pack.id(), pack.pack_type, metadata_info);
            }
        }
        Ok(())
    }
}
