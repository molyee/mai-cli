use std::path::{Path, PathBuf};

pub struct XdgPaths {
    pub config: PathBuf,
    pub data: PathBuf,
    pub cache: PathBuf,
}

impl XdgPaths {
    pub fn new() -> Self {
        let config = dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("~/.config"))
            .join("mai");
        let data = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("~/.local/share"))
            .join("mai");
        let cache = dirs::cache_dir()
            .unwrap_or_else(|| PathBuf::from("~/.cache"))
            .join("mai");
        Self { config, data, cache }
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
    Ok(())
}
