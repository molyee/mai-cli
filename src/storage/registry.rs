use std::path::PathBuf;
use crate::core::{Pack, Version};
use crate::storage::xdg::XdgPaths;

pub struct Registry {
    packs_dir: PathBuf,
}

impl Registry {
    pub fn new(paths: &XdgPaths) -> Self {
        Self {
            packs_dir: paths.packs_dir(),
        }
    }

    pub fn pack_dir(&self, tool: &str, pack: &Pack) -> PathBuf {
        self.packs_dir
            .join(tool)
            .join(&pack.name)
            .join(pack.version.to_string())
    }

    pub fn install_pack(&self, tool: &str, pack: &Pack) -> anyhow::Result<PathBuf> {
        let pack_dir = self.pack_dir(tool, pack);
        std::fs::create_dir_all(&pack_dir)?;
        log::info!("Installed {} to {}", pack.id(), pack_dir.display());
        Ok(pack_dir)
    }

    #[allow(dead_code)]
    pub fn remove_pack(&self, tool: &str, pack: &Pack) -> anyhow::Result<()> {
        let pack_dir = self.pack_dir(tool, pack);
        if pack_dir.exists() {
            std::fs::remove_dir_all(&pack_dir)?;
            log::info!("Removed {}", pack.id());
        }
        Ok(())
    }

    pub fn list_packs(&self, tool: Option<&str>) -> anyhow::Result<Vec<Pack>> {
        let mut packs = Vec::new();
        let base = if let Some(t) = tool {
            self.packs_dir.join(t)
        } else {
            self.packs_dir.clone()
        };

        if !base.exists() {
            return Ok(packs);
        }

        for tool_entry in std::fs::read_dir(&base)? {
            let tool_entry = tool_entry?;
            let tool_name = tool_entry.file_name().to_string_lossy().to_string();

            for pack_entry in std::fs::read_dir(tool_entry.path())? {
                let pack_entry = pack_entry?;
                let pack_name = pack_entry.file_name().to_string_lossy().to_string();

                for version_entry in std::fs::read_dir(pack_entry.path())? {
                    let version_entry = version_entry?;
                    let version_str = version_entry.file_name().to_string_lossy().to_string();
                    if let Ok(version) = Version::parse(&version_str) {
                        let mut pack = Pack::new(&pack_name, crate::core::PackType::Skill, version)
                            .with_tool(&tool_name);
                        
                        // Try to load metadata from manifest.toml if it exists
                        let manifest_path = version_entry.path().join("manifest.toml");
                        if manifest_path.exists()
                            && let Ok(content) = std::fs::read_to_string(&manifest_path)
                            && let Ok(metadata) = toml::from_str::<crate::core::PackMetadata>(&content) {
                            pack = pack.with_metadata(metadata);
                        }
                        
                        packs.push(pack);
                    }
                }
            }
        }

        Ok(packs)
    }

    #[allow(dead_code)]
    pub fn has_pack(&self, tool: &str, pack: &Pack) -> bool {
        self.pack_dir(tool, pack).exists()
    }
}
