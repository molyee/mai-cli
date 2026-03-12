use std::path::{Path, PathBuf};

/// Manages XDG base directories for global installations
pub struct XdgPaths {
    pub config: PathBuf,
    pub data: PathBuf,
    pub cache: PathBuf,
    /// Fallback to ~/.mai if XDG directories are not available
    pub fallback: Option<PathBuf>,
}

impl XdgPaths {
    pub fn new() -> Self {
        let config_dir = dirs::config_dir();
        let data_dir = dirs::data_local_dir();
        let cache_dir = dirs::cache_dir();

        let config = config_dir
            .clone()
            .unwrap_or_else(|| PathBuf::from("~/.config"))
            .join("mai");
        let data = data_dir
            .clone()
            .unwrap_or_else(|| PathBuf::from("~/.local/share"))
            .join("mai");
        let cache = cache_dir
            .clone()
            .unwrap_or_else(|| PathBuf::from("~/.cache"))
            .join("mai");

        // Fallback to ~/.mai if XDG directories are not available
        let fallback = if config_dir.is_none() || data_dir.is_none() || cache_dir.is_none() {
            Some(
                dirs::home_dir()
                    .unwrap_or_else(|| PathBuf::from("~"))
                    .join(".mai"),
            )
        } else {
            None
        };

        Self {
            config,
            data,
            cache,
            fallback,
        }
    }

    /// Create paths for local project installation (.mai/ in project root)
    pub fn local(project_root: &Path) -> Self {
        let mai_dir = project_root.join(".mai");
        Self {
            config: mai_dir.join("config"),
            data: mai_dir.join("packs"),
            cache: mai_dir.join("cache"),
            fallback: None,
        }
    }

    pub fn config_dir(&self) -> &Path {
        &self.config
    }

    pub fn data_dir(&self) -> &Path {
        &self.data
    }

    pub fn cache_dir(&self) -> &Path {
        &self.cache
    }

    pub fn packs_dir(&self) -> PathBuf {
        self.data.join("packs")
    }

    pub fn config_file(&self) -> PathBuf {
        self.config.join("config.toml")
    }

    /// Get the effective base directory (fallback or XDG)
    #[allow(dead_code)]
    pub fn base_dir(&self) -> &Path {
        if let Some(ref fb) = self.fallback {
            fb
        } else {
            &self.data
        }
    }
}

impl Default for XdgPaths {
    fn default() -> Self {
        Self::new()
    }
}

pub fn ensure_dirs(paths: &XdgPaths) -> std::io::Result<()> {
    std::fs::create_dir_all(paths.config_dir())?;
    std::fs::create_dir_all(paths.data_dir())?;
    std::fs::create_dir_all(paths.cache_dir())?;
    std::fs::create_dir_all(paths.packs_dir())?;

    // Also create fallback dirs if needed
    if let Some(ref fb) = paths.fallback {
        std::fs::create_dir_all(fb)?;
        std::fs::create_dir_all(fb.join("packs"))?;
        std::fs::create_dir_all(fb.join("config"))?;
        std::fs::create_dir_all(fb.join("cache"))?;
    }

    Ok(())
}
