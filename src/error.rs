//! Error types for the MAI CLI.
//!
//! This module provides a unified error type using `thiserror` for automatic
//! trait implementations and seamless error conversion via the `From` trait.

use std::path::PathBuf;

/// Unified error type for all MAI operations.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(
        "Pack not found: {0}\n\nHint: Use 'mai list' to see installed packs, or 'mai install {0}' to install it."
    )]
    PackNotFound(String),

    #[error(
        "Tool not found: {0}\n\nAvailable tools: claude, cursor, windsurf\nHint: Use 'mai use <tool>' to switch tools."
    )]
    ToolNotFound(String),

    #[error(
        "Version conflict: {0}\n\nHint: Try specifying an explicit version or run 'mai update' to resolve conflicts."
    )]
    VersionConflict(String),

    #[error(
        "IO error: {0}\n\nContext: Failed to perform file operation. Check permissions and disk space."
    )]
    Io(#[from] std::io::Error),

    #[error("Parse error: {0}\n\nHint: Check the syntax and ensure the file format is valid.")]
    Parse(String),

    #[error("Registry error: {0}")]
    Registry(String),

    #[error("Project error: {0}\n\nHint: Run 'mai project init' to create a new project manifest.")]
    Project(String),

    #[error("Lock file error: {0}\n\nHint: Run 'mai project sync' to regenerate the lock file.")]
    LockFile(String),

    #[error(
        "Network error: {0}\n\nContext: Failed to fetch remote resource. Check your internet connection."
    )]
    Network(String),

    #[error("TOML error: {0}\n\nContext: Failed to parse or serialize TOML configuration.")]
    Toml(#[from] toml::de::Error),

    #[error("TOML serialization error: {0}\n\nContext: Failed to serialize TOML configuration.")]
    TomlSerialize(#[from] toml::ser::Error),

    #[error("Version error: {0}")]
    Version(String),

    #[error("Config error: {0}")]
    Config(String),

    #[error("Path error: {0}")]
    Path(PathBuf),
}

/// Result type alias using the unified Error type.
pub type Result<T, E = Error> = std::result::Result<T, E>;

impl Error {
    #[allow(dead_code)]
    pub fn pack_not_found(pack: impl Into<String>) -> Self {
        Error::PackNotFound(pack.into())
    }

    #[allow(dead_code)]
    pub fn tool_not_found(tool: impl Into<String>) -> Self {
        Error::ToolNotFound(tool.into())
    }

    #[allow(dead_code)]
    pub fn version_conflict(msg: impl Into<String>) -> Self {
        Error::VersionConflict(msg.into())
    }

    #[allow(dead_code)]
    pub fn registry_error(msg: impl Into<String>) -> Self {
        Error::Registry(msg.into())
    }

    #[allow(dead_code)]
    pub fn project_error(msg: impl Into<String>) -> Self {
        Error::Project(msg.into())
    }

    #[allow(dead_code)]
    pub fn lock_file_error(msg: impl Into<String>) -> Self {
        Error::LockFile(msg.into())
    }

    #[allow(dead_code)]
    pub fn network_error(msg: impl Into<String>) -> Self {
        Error::Network(msg.into())
    }

    #[allow(dead_code)]
    pub fn parse_error(msg: impl Into<String>) -> Self {
        Error::Parse(msg.into())
    }

    #[allow(dead_code)]
    pub fn version_error(msg: impl Into<String>) -> Self {
        Error::Version(msg.into())
    }

    #[allow(dead_code)]
    pub fn config_error(msg: impl Into<String>) -> Self {
        Error::Config(msg.into())
    }

    #[allow(dead_code)]
    pub fn path_error(path: PathBuf) -> Self {
        Error::Path(path)
    }
}
