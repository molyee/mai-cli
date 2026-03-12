use crate::core::config::{ProjectInfo, ProjectManifest};
use crate::error::Result;
use std::path::Path;

#[derive(Debug, clap::Args)]
pub struct InitCommand;

impl InitCommand {
    pub fn run(&self) -> Result<()> {
        let mai_toml = Path::new("mai.toml");
        if mai_toml.exists() {
            println!("mai.toml already exists");
            return Ok(());
        }

        let manifest = ProjectManifest {
            project: ProjectInfo {
                name: "my-project".to_string(),
                description: Some("My MAI project".to_string()),
                version: Some("0.1.0".to_string()),
            },
            dependencies: Vec::new(),
        };

        manifest.save(mai_toml)?;
        println!("✓ Created mai.toml");
        println!("\nExample dependency format:");
        println!(
            r#"
[project]
name = "my-project"

[[dependencies]]
tool = "qwen"
name = "aif"
type = "skill"
version = "^1.0.0"

[[dependencies]]
tool = "qwen"
name = "pdf"
type = "command"
version = "latest"
"#
        );
        Ok(())
    }
}
