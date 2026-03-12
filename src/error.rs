use anyhow::Result;

#[allow(dead_code)]
pub type MaiResult<T> = Result<T>;

#[derive(Debug, thiserror::Error)]
#[allow(dead_code)]
pub enum MaiError {
    #[error("Pack not found: {0}\n\nHint: Use 'mai list' to see installed packs, or 'mai install {0}' to install it.")]
    PackNotFound(String),

    #[error("Tool not found: {0}\n\nAvailable tools: claude, cursor, windsurf\nHint: Use 'mai use <tool>' to switch tools.")]
    ToolNotFound(String),

    #[error("Version conflict: {0}\n\nHint: Try specifying an explicit version or run 'mai update' to resolve conflicts.")]
    VersionConflict(String),

    #[error("IO error: {0}\n\nContext: Failed to perform file operation. Check permissions and disk space.")]
    IoError(#[from] std::io::Error),

    #[error("Parse error: {0}\n\nHint: Check the syntax and ensure the file format is valid.")]
    ParseError(String),

    #[error("Registry error: {0}")]
    RegistryError(String),

    #[error("Project error: {0}\n\nHint: Run 'mai project init' to create a new project manifest.")]
    ProjectError(String),

    #[error("Lock file error: {0}\n\nHint: Run 'mai project sync' to regenerate the lock file.")]
    LockFileError(String),

    #[error("Network error: {0}\n\nContext: Failed to fetch remote resource. Check your internet connection.")]
    NetworkError(String),
}

impl MaiError {
    #[allow(dead_code)]
    pub fn pack_not_found(pack: impl Into<String>) -> Self {
        MaiError::PackNotFound(pack.into())
    }

    #[allow(dead_code)]
    pub fn tool_not_found(tool: impl Into<String>) -> Self {
        MaiError::ToolNotFound(tool.into())
    }

    #[allow(dead_code)]
    pub fn version_conflict(msg: impl Into<String>) -> Self {
        MaiError::VersionConflict(msg.into())
    }

    #[allow(dead_code)]
    pub fn registry_error(msg: impl Into<String>) -> Self {
        MaiError::RegistryError(msg.into())
    }

    #[allow(dead_code)]
    pub fn project_error(msg: impl Into<String>) -> Self {
        MaiError::ProjectError(msg.into())
    }

    #[allow(dead_code)]
    pub fn lock_file_error(msg: impl Into<String>) -> Self {
        MaiError::LockFileError(msg.into())
    }

    #[allow(dead_code)]
    pub fn network_error(msg: impl Into<String>) -> Self {
        MaiError::NetworkError(msg.into())
    }
}
