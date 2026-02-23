//! Configuration management for Chakravyuh
//!
//! Handles chakravyuh.yaml policy files with default excludes and workspace settings.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fs;
use std::path::Path;

/// Default exclude patterns (directories/files to skip during scans)
pub const DEFAULT_EXCLUDES: &[&str] = &[
    ".git",
    "node_modules",
    "target",
    ".agentbox",
    ".chakravyuh",
    ".venv",
    "venv",
    "dist",
    "build",
    "__pycache__",
    ".pytest_cache",
    ".tox",
    "*.egg-info",
    ".cargo",
];

/// Policy configuration for Chakravyuh
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Default CPU quota percent (0-100+)
    #[serde(default)]
    pub cpu_percent: Option<u64>,

    /// Default memory limit in MB
    #[serde(default)]
    pub mem_mb: Option<u64>,

    /// Default max number of processes
    #[serde(default)]
    pub pids: Option<u64>,

    /// Default timeout in seconds
    #[serde(default)]
    pub timeout_s: Option<u64>,

    /// Workspace include patterns (globs)
    #[serde(default)]
    pub includes: Vec<String>,

    /// Workspace exclude patterns (globs)
    #[serde(default)]
    pub excludes: Vec<String>,

    /// Network rules (future use)
    #[serde(default)]
    pub network: Option<std::collections::HashMap<String, serde_json::Value>>,

    /// Filesystem rules (future use)
    #[serde(default)]
    pub fs: Option<std::collections::HashMap<String, serde_json::Value>>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            cpu_percent: None,
            mem_mb: None,
            pids: None,
            timeout_s: None,
            includes: Vec::new(),
            excludes: DEFAULT_EXCLUDES.iter().map(|s| s.to_string()).collect(),
            network: None,
            fs: None,
        }
    }
}

impl Config {
    /// Load configuration from chakravyuh.yaml in workspace root
    /// Returns default config if file doesn't exist
    pub fn load(workspace_root: &Path) -> Result<Self> {
        let config_path = workspace_root.join("chakravyuh.yaml");

        if !config_path.exists() {
            // Return default config
            return Ok(Config::default());
        }

        let content = fs::read_to_string(&config_path)
            .with_context(|| format!("failed to read {}", config_path.display()))?;

        let config: Config = serde_yaml::from_str(&content)
            .context("failed to parse chakravyuh.yaml")?;

        Ok(config)
    }

    /// Create a default chakravyuh.yaml template in workspace
    pub fn create_template(workspace_root: &Path) -> Result<()> {
        let config_path = workspace_root.join("chakravyuh.yaml");

        if config_path.exists() {
            return Ok(());
        }

        let template = Config::default();
        let yaml = serde_yaml::to_string(&template)
            .context("failed to serialize config")?;

        fs::write(&config_path, yaml)
            .with_context(|| format!("failed to write {}", config_path.display()))?;

        Ok(())
    }

    /// Get effective excludes: union of default + configured excludes
    pub fn get_excludes(&self) -> HashSet<String> {
        let mut set = HashSet::new();
        for exclude in DEFAULT_EXCLUDES {
            set.insert(exclude.to_string());
        }
        for exclude in &self.excludes {
            set.insert(exclude.clone());
        }
        set
    }

    /// Check if a path should be excluded based on patterns
    pub fn should_exclude(&self, path: &str) -> bool {
        let excludes = self.get_excludes();
        for exclude in excludes {
            // Simple glob matching: support * wildcard
            if self.glob_match(&exclude, path) {
                return true;
            }
        }
        false
    }

    /// Simple glob pattern matcher
    fn glob_match(&self, pattern: &str, path: &str) -> bool {
        // Handle exact match and wildcard patterns
        if pattern == path {
            return true;
        }

        // Handle directory patterns like ".git/"
        if pattern.ends_with('/') {
            let dir_pattern = &pattern[..pattern.len() - 1];
            if path == dir_pattern || path.starts_with(&format!("{}/", dir_pattern)) {
                return true;
            }
        }

        // Handle wildcard patterns
        if pattern.contains('*') {
            if pattern == "*" {
                return true;
            }
            if let Some(star_pos) = pattern.find('*') {
                let prefix = &pattern[..star_pos];
                let suffix = &pattern[star_pos + 1..];

                if prefix.is_empty() {
                    return path.ends_with(suffix);
                }
                if suffix.is_empty() {
                    return path.starts_with(prefix);
                }
                return path.starts_with(prefix) && path.ends_with(suffix);
            }
        }

        // Check if path component matches (for directory names, without recursion)
        for component in path.split('/') {
            if component == pattern {
                return true;
            }
        }

        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_excludes() {
        let config = Config::default();
        assert!(config.should_exclude(".git"));
        assert!(config.should_exclude("node_modules"));
        assert!(config.should_exclude("target"));
    }

    #[test]
    fn test_glob_matching() {
        let config = Config::default();
        assert!(config.glob_match(".git", ".git"));
        assert!(config.glob_match(".git/", ".git"));
        assert!(config.glob_match(".git/", ".git/objects"));
        assert!(config.glob_match("*.egg-info", "mypackage.egg-info"));
    }
}
