use crate::core::MaiConfig;
use crate::error::Result;
use crate::storage::XdgPaths;
use clap::Args;

#[derive(Debug, Args)]
pub struct UseCommand {
    /// Tool name to switch to (e.g., qwen, claude)
    pub tool: String,
}

impl UseCommand {
    pub fn run(&self) -> Result<()> {
        let paths = XdgPaths::new();
        let config_path = paths.config_file();

        let mut config = if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)?;
            toml::from_str::<MaiConfig>(&content).unwrap_or_default()
        } else {
            MaiConfig::new()
        };

        config.set_active_tool(&self.tool);

        std::fs::create_dir_all(paths.config_dir())?;
        let content = toml::to_string_pretty(&config)?;
        std::fs::write(&config_path, content)?;

        println!("✓ Switched to tool: {}", self.tool);
        Ok(())
    }
}
