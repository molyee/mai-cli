use crate::core::{InstallScope, MaiConfig};
use crate::error::Result;
use crate::storage::{Registry, XdgPaths};
use clap::Args;

#[derive(Debug, Args)]
pub struct ListCommand {
    /// Filter by tool name
    #[arg(short, long)]
    pub tool: Option<String>,

    /// List all tools
    #[arg(short, long)]
    pub all: bool,

    /// List only global packs
    #[arg(long, conflicts_with = "local")]
    pub global: bool,

    /// List only local packs
    #[arg(long, conflicts_with = "global")]
    pub local: bool,
}

impl ListCommand {
    pub fn run(&self) -> Result<()> {
        let scope = if self.global {
            Some(InstallScope::Global)
        } else if self.local {
            Some(InstallScope::Local)
        } else {
            None
        };

        let paths = XdgPaths::new();
        let registry = Registry::new(&paths);

        if let Some(ref tool) = self.tool {
            self.list_tool_packs(&registry, tool, scope)?;
        } else if self.all {
            self.list_all(&registry, scope)?;
        } else {
            self.list_active(&paths, &registry, scope)?;
        }

        Ok(())
    }

    fn list_active(
        &self,
        paths: &XdgPaths,
        registry: &Registry,
        scope: Option<InstallScope>,
    ) -> Result<()> {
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
                self.list_tool_packs(registry, tool, scope)?;
            }
            None => {
                println!("No active tool. Use 'mai use <tool>' to set one.");
            }
        }
        Ok(())
    }

    fn list_tool_packs(
        &self,
        registry: &Registry,
        tool: &str,
        scope: Option<InstallScope>,
    ) -> Result<()> {
        let packs = registry.list_packs(Some(tool), scope)?;
        if packs.is_empty() {
            let scope_msg = match scope {
                Some(InstallScope::Global) => "global ",
                Some(InstallScope::Local) => "local ",
                None => "",
            };
            println!("No {}packs installed for tool: {}", scope_msg, tool);
        } else {
            println!("Packs for {}:", tool);
            for pack in packs {
                let metadata_info = pack
                    .metadata
                    .description
                    .as_ref()
                    .map(|d| format!(" - {}", d))
                    .unwrap_or_default();
                println!(
                    "  [{}] {} {} ({}){}",
                    pack.scope, pack.name, pack.version, pack.pack_type, metadata_info
                );
            }
        }
        Ok(())
    }

    fn list_all(&self, registry: &Registry, scope: Option<InstallScope>) -> Result<()> {
        let packs = registry.list_packs(None, scope)?;
        if packs.is_empty() {
            println!("No packs installed.");
        } else {
            println!("Installed packs:");
            for pack in packs {
                let metadata_info = pack
                    .metadata
                    .description
                    .as_ref()
                    .map(|d| format!(" - {}", d))
                    .unwrap_or_default();
                println!(
                    "  [{}] {} {}{}",
                    pack.scope,
                    pack.id(),
                    pack.pack_type,
                    metadata_info
                );
            }
        }
        Ok(())
    }
}
