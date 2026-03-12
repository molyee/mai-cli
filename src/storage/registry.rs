use crate::core::{InstallScope, Pack, Version};
use crate::error::Result;
use crate::storage::xdg::XdgPaths;
use std::path::{Path, PathBuf};

pub struct Registry {
    global_packs_dir: PathBuf,
    local_packs_dir: Option<PathBuf>,
}

impl Registry {
    pub fn new(paths: &XdgPaths) -> Self {
        Self {
            global_packs_dir: paths.packs_dir(),
            local_packs_dir: None,
        }
    }

    /// Create a registry with local project support
    #[allow(dead_code)]
    pub fn with_local(paths: &XdgPaths, project_root: &Path) -> Self {
        Self {
            global_packs_dir: paths.packs_dir(),
            local_packs_dir: Some(project_root.join(".mai").join("packs")),
        }
    }

    /// Get packs directory for the given scope
    fn packs_dir_for_scope(&self, scope: InstallScope) -> &Path {
        match scope {
            InstallScope::Global => &self.global_packs_dir,
            InstallScope::Local => self
                .local_packs_dir
                .as_ref()
                .unwrap_or(&self.global_packs_dir),
        }
    }

    pub fn pack_dir(&self, tool: &str, pack: &Pack) -> PathBuf {
        let base = self.packs_dir_for_scope(pack.scope);
        base.join(tool)
            .join(&pack.name)
            .join(pack.version.to_string())
    }

    pub fn install_pack(&self, tool: &str, pack: &Pack) -> Result<PathBuf> {
        let pack_dir = self.pack_dir(tool, pack);
        std::fs::create_dir_all(&pack_dir)?;
        log::info!("Installed {} to {}", pack.id(), pack_dir.display());
        Ok(pack_dir)
    }

    pub fn remove_pack(&self, tool: &str, pack: &Pack) -> Result<()> {
        let pack_dir = self.pack_dir(tool, pack);
        if pack_dir.exists() {
            std::fs::remove_dir_all(&pack_dir)?;
            log::info!("Removed {}", pack.id());
        }
        Ok(())
    }

    /// List packs for a given scope, or all scopes if scope is None
    pub fn list_packs(&self, tool: Option<&str>, scope: Option<InstallScope>) -> Result<Vec<Pack>> {
        let mut packs = Vec::new();

        let scopes = match scope {
            Some(s) => vec![s],
            None => vec![InstallScope::Local, InstallScope::Global],
        };

        for scope in scopes {
            let base = self.packs_dir_for_scope(scope);
            if !base.exists() {
                continue;
            }

            // If tool is specified, only look in that tool's directory
            let tool_dirs = if let Some(t) = tool {
                vec![base.join(t)]
            } else {
                std::fs::read_dir(base)?
                    .filter_map(|e| e.ok())
                    .filter(|e| e.path().is_dir())
                    .map(|e| e.path())
                    .collect()
            };

            for tool_path in tool_dirs {
                if !tool_path.exists() {
                    continue;
                }

                let tool_name = tool_path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();

                for pack_entry in std::fs::read_dir(&tool_path)? {
                    let pack_entry = pack_entry?;
                    let pack_name = pack_entry.file_name().to_string_lossy().to_string();

                    for version_entry in std::fs::read_dir(pack_entry.path())? {
                        let version_entry = version_entry?;
                        let version_str = version_entry.file_name().to_string_lossy().to_string();
                        if let Ok(version) = Version::parse(&version_str) {
                            let mut pack =
                                Pack::new(&pack_name, crate::core::PackType::Skill, version)
                                    .with_tool(&tool_name)
                                    .with_scope(scope);

                            // Try to load metadata from manifest.toml if it exists
                            let manifest_path = version_entry.path().join("manifest.toml");
                            if manifest_path.exists()
                                && let Ok(content) = std::fs::read_to_string(&manifest_path)
                                && let Ok(metadata) =
                                    toml::from_str::<crate::core::PackMetadata>(&content)
                            {
                                pack = pack.with_metadata(metadata);
                            }

                            packs.push(pack);
                        }
                    }
                }
            }
        }

        Ok(packs)
    }

    /// Check if a pack is installed in the given scope
    #[allow(dead_code)]
    pub fn has_pack(&self, tool: &str, pack: &Pack) -> bool {
        self.pack_dir(tool, pack).exists()
    }

    /// Find a pack by name and type, checking local first, then global
    pub fn find_pack(
        &self,
        tool: &str,
        name: &str,
        pack_type: crate::core::PackType,
    ) -> Option<Pack> {
        // Check local first
        if let Ok(local_packs) = self.list_packs(Some(tool), Some(InstallScope::Local))
            && let Some(pack) = local_packs
                .into_iter()
                .find(|p| p.name == name && p.pack_type == pack_type)
        {
            return Some(pack);
        }

        // Then check global
        if let Ok(global_packs) = self.list_packs(Some(tool), Some(InstallScope::Global))
            && let Some(pack) = global_packs
                .into_iter()
                .find(|p| p.name == name && p.pack_type == pack_type)
        {
            return Some(pack);
        }

        None
    }
}
