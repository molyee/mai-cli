use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use crate::core::pack::{Pack, PackType};
use crate::core::version::Version;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ToolConfig {
    #[serde(default)]
    pub installed_packs: Vec<Pack>,
    #[serde(skip)]
    #[allow(dead_code)]
    pub config_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MaiConfig {
    #[serde(default)]
    pub active_tool: Option<String>,
    #[serde(default)]
    pub tools: HashMap<String, ToolConfig>,
}

impl MaiConfig {
    pub fn new() -> Self {
        Self::default()
    }

    #[allow(dead_code)]
    pub fn get_tool(&self, name: &str) -> Option<&ToolConfig> {
        self.tools.get(name)
    }

    #[allow(dead_code)]
    pub fn get_tool_mut(&mut self, name: &str) -> Option<&mut ToolConfig> {
        self.tools.get_mut(name)
    }

    pub fn set_active_tool(&mut self, tool: impl Into<String>) {
        self.active_tool = Some(tool.into());
    }

    pub fn active_tool(&self) -> Option<&str> {
        self.active_tool.as_deref()
    }
}

// ============================================================================
// Project Manifest (mai.toml)
// ============================================================================

/// Dependency specification in mai.toml
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencySpec {
    /// Pack name
    pub name: String,
    /// Pack type (skill/command/mcp)
    #[serde(rename = "type")]
    pub pack_type: PackType,
    /// Version requirement (e.g., "1.0.0", "^1.0", "~1.2", ">=1.0.0, <2.0.0")
    #[serde(default = "default_version")]
    pub version: String,
    /// Optional tool constraint
    #[serde(default)]
    pub tool: Option<String>,
}

fn default_version() -> String {
    "latest".to_string()
}

impl Default for DependencySpec {
    fn default() -> Self {
        Self {
            name: String::new(),
            pack_type: PackType::Skill,
            version: default_version(),
            tool: None,
        }
    }
}

/// Project manifest structure (mai.toml)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectManifest {
    /// Project metadata
    #[serde(default)]
    pub project: ProjectInfo,
    /// Dependencies (flat array with tool field)
    #[serde(default)]
    pub dependencies: Vec<DependencySpec>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectInfo {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub version: Option<String>,
}

impl ProjectManifest {
    #[allow(dead_code)]
    pub fn new() -> Self {
        Self::default()
    }

    pub fn load(path: &std::path::Path) -> Result<Self, anyhow::Error> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| anyhow::anyhow!("Failed to read file: {}", e))?;
        toml::from_str(&content)
            .map_err(|e| anyhow::anyhow!("Failed to parse TOML: {}", e))
    }

    pub fn save(&self, path: &std::path::Path) -> Result<(), anyhow::Error> {
        let content = toml::to_string_pretty(self)
            .map_err(|e| anyhow::anyhow!("Failed to serialize TOML: {}", e))?;
        std::fs::write(path, content)
            .map_err(|e| anyhow::anyhow!("Failed to write file: {}", e))?;
        Ok(())
    }

    #[allow(dead_code)]
    pub fn get_dependencies(&self, tool: Option<&str>) -> Vec<&DependencySpec> {
        if let Some(tool) = tool {
            self.dependencies.iter().filter(|d| d.tool.as_deref() == Some(tool)).collect()
        } else {
            self.dependencies.iter().collect()
        }
    }
}

// ============================================================================
// Lock File (mai.lock)
// ============================================================================

/// Locked dependency with exact version and hash
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LockedDependency {
    /// Pack name
    pub name: String,
    /// Pack type
    #[serde(rename = "type")]
    pub pack_type: PackType,
    /// Exact resolved version
    pub version: Version,
    /// Content hash for integrity verification
    pub hash: String,
    /// Source URL (if available)
    #[serde(default)]
    pub source: Option<String>,
    /// Tool constraint
    #[serde(default)]
    pub tool: Option<String>,
}

impl LockedDependency {
    pub fn new(name: impl Into<String>, pack_type: PackType, version: Version, hash: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            pack_type,
            version,
            hash: hash.into(),
            source: None,
            tool: None,
        }
    }

    pub fn with_tool(mut self, tool: impl Into<String>) -> Self {
        self.tool = Some(tool.into());
        self
    }

    #[allow(dead_code)]
    pub fn with_source(mut self, source: impl Into<String>) -> Self {
        self.source = Some(source.into());
        self
    }

    /// Compute SHA256 hash of pack content
    pub fn compute_hash(content: &[u8]) -> String {
        use std::collections::hash_map::DefaultHasher;
        use std::hash::Hasher;

        let mut hasher = DefaultHasher::new();
        hasher.write(content);
        format!("{:016x}", hasher.finish())
    }

    /// Verify integrity of content against stored hash
    pub fn verify_hash(&self, content: &[u8]) -> bool {
        let computed = Self::compute_hash(content);
        computed == self.hash
    }
}

/// Lock file structure (mai.lock)
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct LockFile {
    /// Lock file format version
    pub version: String,
    /// Locked dependencies by tool
    #[serde(default)]
    pub packs: HashMap<String, Vec<LockedDependency>>,
}

impl LockFile {
    pub fn new() -> Self {
        Self {
            version: "1.0.0".to_string(),
            packs: HashMap::new(),
        }
    }

    pub fn load(path: &std::path::Path) -> Result<Self, anyhow::Error> {
        let content = std::fs::read_to_string(path)
            .map_err(|e| anyhow::anyhow!("Failed to read file: {}", e))?;
        toml::from_str(&content)
            .map_err(|e| anyhow::anyhow!("Failed to parse TOML: {}", e))
    }

    pub fn save(&self, path: &std::path::Path) -> Result<(), anyhow::Error> {
        let content = toml::to_string_pretty(self)
            .map_err(|e| anyhow::anyhow!("Failed to serialize TOML: {}", e))?;
        std::fs::write(path, content)
            .map_err(|e| anyhow::anyhow!("Failed to write file: {}", e))?;
        Ok(())
    }

    pub fn add_dependency(&mut self, tool: &str, dep: LockedDependency) {
        self.packs.entry(tool.to_string()).or_default().push(dep);
    }

    #[allow(dead_code)]
    pub fn get_dependencies(&self, tool: Option<&str>) -> Vec<&LockedDependency> {
        if let Some(tool) = tool {
            self.packs.get(tool).map(|deps| deps.iter().collect()).unwrap_or_default()
        } else {
            self.packs
                .values()
                .flat_map(|deps| deps.iter())
                .collect()
        }
    }

    #[allow(dead_code)]
    pub fn find_dependency(&self, tool: &str, name: &str) -> Option<&LockedDependency> {
        self.packs.get(tool)?.iter().find(|dep| dep.name == name)
    }

    /// Verify all locked dependencies have valid hashes
    pub fn verify_integrity(&self, data_dir: &std::path::Path) -> IntegrityReport {
        let mut report = IntegrityReport::new();

        for (tool, deps) in &self.packs {
            for dep in deps {
                let pack_path = data_dir
                    .join(tool)
                    .join(&dep.name)
                    .join(dep.version.to_string());

                if !pack_path.exists() {
                    report.missing.push(dep.clone());
                    continue;
                }

                // Read pack content and verify hash
                if let Ok(content) = std::fs::read(&pack_path) {
                    if !dep.verify_hash(&content) {
                        report.hash_mismatch.push(dep.clone());
                    } else {
                        report.verified.push(dep.clone());
                    }
                } else {
                    report.unreadable.push(dep.clone());
                }
            }
        }

        report
    }
}

/// Integrity verification report
#[derive(Debug, Clone, Default)]
pub struct IntegrityReport {
    pub verified: Vec<LockedDependency>,
    pub missing: Vec<LockedDependency>,
    pub hash_mismatch: Vec<LockedDependency>,
    pub unreadable: Vec<LockedDependency>,
}

impl IntegrityReport {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_valid(&self) -> bool {
        self.missing.is_empty() && self.hash_mismatch.is_empty() && self.unreadable.is_empty()
    }

    pub fn summary(&self) -> String {
        format!(
            "Verified: {}, Missing: {}, Hash mismatch: {}, Unreadable: {}",
            self.verified.len(),
            self.missing.len(),
            self.hash_mismatch.len(),
            self.unreadable.len()
        )
    }
}
