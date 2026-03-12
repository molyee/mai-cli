use crate::core::config::{DependencySpec, LockFile, ProjectManifest};
use crate::core::{Version, VersionReq};
use crate::error::{Error, Result};
use crate::storage::XdgPaths;
use std::path::Path;

#[derive(Debug, clap::Args)]
pub struct SyncCommand;

impl SyncCommand {
    pub fn run(&self) -> Result<()> {
        let mai_toml = Path::new("mai.toml");
        if !mai_toml.exists() {
            return Err(Error::project_error(
                "mai.toml not found. Run 'mai init' first.",
            ));
        }

        let manifest = ProjectManifest::load(mai_toml)?;
        let paths = XdgPaths::new();
        let mut lock_file = LockFile::new();

        println!("Syncing project dependencies...");

        let mut deps_by_tool: std::collections::HashMap<String, Vec<&DependencySpec>> =
            std::collections::HashMap::new();
        for dep in &manifest.dependencies {
            let tool = dep.tool.clone().unwrap_or_else(|| "default".to_string());
            deps_by_tool.entry(tool).or_default().push(dep);
        }

        for (tool, deps) in &deps_by_tool {
            println!("\nTool: {}", tool);

            for dep in deps {
                print!("  Resolving {}@{}... ", dep.name, dep.version);

                let version_req = VersionReq::parse(&dep.version).map_err(|e| {
                    Error::version_error(format!("Invalid version for {}: {}", dep.name, e))
                })?;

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

                let mut available_versions = Vec::new();
                if let Ok(entries) = std::fs::read_dir(&pack_dir) {
                    for entry in entries.flatten() {
                        if let Ok(name) = entry.file_name().into_string()
                            && let Ok(v) = Version::parse(&name)
                        {
                            available_versions.push(v);
                        }
                    }
                }

                if available_versions.is_empty() {
                    println!("✗ (no versions available)");
                    continue;
                }

                let best_version =
                    version_req
                        .select_best(&available_versions)
                        .ok_or_else(|| {
                            Error::version_error(format!(
                                "No matching version for {}@{}",
                                dep.name, dep.version
                            ))
                        })?;

                let version_path = pack_dir.join(best_version.to_string());
                let content = std::fs::read(&version_path).unwrap_or_default();
                let hash = crate::core::config::LockedDependency::compute_hash(&content);

                let locked = crate::core::config::LockedDependency::new(
                    &dep.name,
                    dep.pack_type,
                    best_version.clone(),
                    hash,
                )
                .with_tool(tool);

                lock_file.add_dependency(tool, locked);
                println!("✓ {}", best_version);
            }
        }

        lock_file.save(Path::new("mai.lock"))?;
        println!(
            "\n✓ Generated mai.lock with {} locked dependencies",
            lock_file.packs.values().map(|v| v.len()).sum::<usize>()
        );

        Ok(())
    }
}
