use crate::core::version::Version;
use serde::{Deserialize, Serialize};

/// Installation scope for a pack
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum InstallScope {
    /// Global installation (user-wide, in XDG directories)
    Global,
    /// Local installation (project-specific, in .mai/ directory)
    #[default]
    Local,
}

impl std::fmt::Display for InstallScope {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            InstallScope::Global => write!(f, "global"),
            InstallScope::Local => write!(f, "local"),
        }
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum PackType {
    Skill,
    Command,
    Mcp,
}

impl std::fmt::Display for PackType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PackType::Skill => write!(f, "skill"),
            PackType::Command => write!(f, "command"),
            PackType::Mcp => write!(f, "mcp"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackMetadata {
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub source_url: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub license: Option<String>,
}

impl PackMetadata {
    pub fn new() -> Self {
        Self {
            description: None,
            source_url: None,
            author: None,
            license: None,
        }
    }

    pub fn with_description(mut self, desc: impl Into<String>) -> Self {
        self.description = Some(desc.into());
        self
    }

    pub fn with_source_url(mut self, url: impl Into<String>) -> Self {
        self.source_url = Some(url.into());
        self
    }

    #[allow(dead_code)]
    pub fn with_author(mut self, author: impl Into<String>) -> Self {
        self.author = Some(author.into());
        self
    }

    #[allow(dead_code)]
    pub fn with_license(mut self, license: impl Into<String>) -> Self {
        self.license = Some(license.into());
        self
    }
}

impl Default for PackMetadata {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pack {
    pub name: String,
    #[serde(rename = "type")]
    pub pack_type: PackType,
    pub version: Version,
    #[serde(default)]
    pub tool: Option<String>,
    #[serde(default)]
    pub metadata: PackMetadata,
    #[serde(default)]
    pub scope: InstallScope,
}

impl Pack {
    pub fn new(name: impl Into<String>, pack_type: PackType, version: Version) -> Self {
        Self {
            name: name.into(),
            pack_type,
            version,
            tool: None,
            metadata: PackMetadata::new(),
            scope: InstallScope::default(),
        }
    }

    pub fn with_tool(mut self, tool: impl Into<String>) -> Self {
        self.tool = Some(tool.into());
        self
    }

    pub fn with_metadata(mut self, metadata: PackMetadata) -> Self {
        self.metadata = metadata;
        self
    }

    pub fn with_scope(mut self, scope: InstallScope) -> Self {
        self.scope = scope;
        self
    }

    pub fn id(&self) -> String {
        format!(
            "{}/{}/{}@{}",
            self.scope,
            self.tool.as_deref().unwrap_or("*"),
            self.name,
            self.version
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pack_id() {
        let pack = Pack::new("aif", PackType::Skill, Version::new(1, 0, 0));
        assert_eq!(pack.id(), "local/*/aif@1.0.0");

        let pack_with_tool = pack.clone().with_tool("qwen");
        assert_eq!(pack_with_tool.id(), "local/qwen/aif@1.0.0");

        let pack_global = Pack::new("aif", PackType::Skill, Version::new(1, 0, 0))
            .with_tool("qwen")
            .with_scope(InstallScope::Global);
        assert_eq!(pack_global.id(), "global/qwen/aif@1.0.0");
    }

    #[test]
    fn test_pack_metadata() {
        let metadata = PackMetadata::new()
            .with_description("A test pack")
            .with_source_url("https://github.com/example/pack")
            .with_author("Test Author")
            .with_license("MIT");

        assert_eq!(metadata.description, Some("A test pack".to_string()));
        assert_eq!(
            metadata.source_url,
            Some("https://github.com/example/pack".to_string())
        );
        assert_eq!(metadata.author, Some("Test Author".to_string()));
        assert_eq!(metadata.license, Some("MIT".to_string()));
    }

    #[test]
    fn test_install_scope_default() {
        let scope = InstallScope::default();
        assert_eq!(scope, InstallScope::Local);
    }

    #[test]
    fn test_install_scope_display() {
        assert_eq!(InstallScope::Local.to_string(), "local");
        assert_eq!(InstallScope::Global.to_string(), "global");
    }
}
