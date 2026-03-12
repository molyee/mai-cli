use clap::{Args, Subcommand};
use std::path::Path;
use crate::core::config::{ProjectManifest, ProjectInfo, LockFile, LockedDependency, DependencySpec};
use crate::core::version::{Version, VersionReq};
use crate::storage::XdgPaths;
use crate::error::{Error, Result};

#[derive(Debug, Args)]
pub struct ProjectCommand {
    #[command(subcommand)]
    pub subcommand: ProjectSubcommand,
}

#[derive(Debug, Subcommand)]
pub enum ProjectSubcommand {
    /// Initialize a new mai project
    Init,
    /// Sync project packs with global registry
    Sync,
    /// Verify lock file integrity
    Check,
}

impl ProjectCommand {
    pub fn run(&self) -> Result<()> {
        match self.subcommand {
            ProjectSubcommand::Init => self.init(),
            ProjectSubcommand::Sync => self.sync(),
            ProjectSubcommand::Check => self.check(),
        }
    }

    fn init(&self) -> Result<()> {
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
        println!(r#"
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
"#);
        Ok(())
    }

    fn sync(&self) -> Result<()> {
        let mai_toml = Path::new("mai.toml");
        if !mai_toml.exists() {
            return Err(Error::project_error("mai.toml not found. Run 'mai project init' first."));
        }

        let manifest = ProjectManifest::load(mai_toml)?;
        let paths = XdgPaths::new();
        let mut lock_file = LockFile::new();

        println!("Syncing project dependencies...");

        // Group dependencies by tool
        let mut deps_by_tool: std::collections::HashMap<String, Vec<&DependencySpec>> = std::collections::HashMap::new();
        for dep in &manifest.dependencies {
            let tool = dep.tool.clone().unwrap_or_else(|| "default".to_string());
            deps_by_tool.entry(tool).or_default().push(dep);
        }

        for (tool, deps) in &deps_by_tool {
            println!("\nTool: {}", tool);
            
            for dep in deps {
                print!("  Resolving {}@{}... ", dep.name, dep.version);
                
                let version_req = VersionReq::parse(&dep.version)
                    .map_err(|e| Error::version_error(format!("Invalid version for {}: {}", dep.name, e)))?;
                
                // Try to find matching pack in registry
                let pack_type_str = dep.pack_type.to_string();
                let packs_dir = paths.data_dir().join("packs").join(&pack_type_str);
                
                if !packs_dir.exists() {
                    println!("✗ (packs directory not found)");
                    continue;
                }

                let pack_dir = packs_dir.join(&dep.name);
                if !pack_dir.exists() {
                    println!("✗ (pack not found)");
                    continue;
                }

                // Find best matching version
                let mut available_versions = Vec::new();
                if let Ok(entries) = std::fs::read_dir(&pack_dir) {
                    for entry in entries.flatten() {
                        if let Ok(name) = entry.file_name().into_string()
                            && let Ok(v) = Version::parse(&name) {
                            available_versions.push(v);
                        }
                    }
                }

                if available_versions.is_empty() {
                    println!("✗ (no versions available)");
                    continue;
                }

                let best_version = version_req.select_best(&available_versions)
                    .ok_or_else(|| Error::version_error(format!("No matching version for {}@{}", dep.name, dep.version)))?;

                // Read pack content and compute hash
                let version_path = pack_dir.join(best_version.to_string());
                let content = std::fs::read(&version_path).unwrap_or_default();
                let hash = LockedDependency::compute_hash(&content);

                let locked = LockedDependency::new(&dep.name, dep.pack_type, best_version.clone(), hash)
                    .with_tool(tool);

                lock_file.add_dependency(tool, locked);
                println!("✓ {}", best_version);
            }
        }

        // Save lock file
        lock_file.save(Path::new("mai.lock"))?;
        println!("\n✓ Generated mai.lock with {} locked dependencies", 
            lock_file.packs.values().map(|v| v.len()).sum::<usize>());
        
        Ok(())
    }

    fn check(&self) -> Result<()> {
        let mai_lock = Path::new("mai.lock");
        if !mai_lock.exists() {
            return Err(Error::project_error("mai.lock not found. Run 'mai project sync' first."));
        }

        let lock_file = LockFile::load(mai_lock)?;
        let paths = XdgPaths::new();
        let report = lock_file.verify_integrity(paths.data_dir());

        println!("Lock file integrity check:");
        println!("  {}", report.summary());

        if !report.is_valid() {
            if !report.missing.is_empty() {
                println!("\nMissing packs:");
                for dep in &report.missing {
                    println!("  - {}/{}@{}", dep.tool.as_deref().unwrap_or("*"), dep.name, dep.version);
                }
            }

            if !report.hash_mismatch.is_empty() {
                println!("\nHash mismatches (content modified):");
                for dep in &report.hash_mismatch {
                    println!("  - {}/{}@{}", dep.tool.as_deref().unwrap_or("*"), dep.name, dep.version);
                }
            }

            if !report.unreadable.is_empty() {
                println!("\nUnreadable packs:");
                for dep in &report.unreadable {
                    println!("  - {}/{}@{}", dep.tool.as_deref().unwrap_or("*"), dep.name, dep.version);
                }
            }

            return Err(Error::project_error("Lock file integrity check failed"));
        }

        println!("\n✓ All {} packs verified successfully", report.verified.len());
        Ok(())
    }
}
