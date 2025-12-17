use serde::{Deserialize, Serialize};
use crate::generator::TocStyle;
use anyhow::{Result, Context};
use std::path::Path;
use std::fs;

/// Configuration options for mdtoc.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub toc: TocConfig,
    
    #[serde(default)]
    pub markers: MarkersConfig,
    
    #[serde(default)]
    pub exclusions: ExclusionsConfig,
    
    #[serde(default)]
    pub batch: BatchConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TocConfig {
    #[serde(default = "default_style")]
    pub style: String,
    
    #[serde(default)]
    pub ordered: bool,
    
    #[serde(default = "default_indent")]
    pub indent: String,
    
    #[serde(default = "default_max_depth")]
    pub max_depth: usize,
    
    #[serde(default = "default_min_depth")]
    pub min_depth: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MarkersConfig {
    #[serde(default = "default_start_marker")]
    pub start: String,
    
    #[serde(default = "default_end_marker")]
    pub end: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExclusionsConfig {
    #[serde(default)]
    pub exclude_text: Vec<String>,
    
    #[serde(default = "default_exclude_dirs")]
    pub exclude_dirs: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BatchConfig {
    #[serde(default = "default_include")]
    pub include: Vec<String>,
}

// Default value functions
fn default_style() -> String {
    "github".to_string()
}

fn default_indent() -> String {
    "  ".to_string()
}

fn default_max_depth() -> usize {
    6
}

fn default_min_depth() -> usize {
    1
}

fn default_start_marker() -> String {
    "<!-- TOC -->".to_string()
}

fn default_end_marker() -> String {
    "<!-- /TOC -->".to_string()
}

fn default_exclude_dirs() -> Vec<String> {
    vec![
        "node_modules".to_string(),
        "target".to_string(),
        ".git".to_string(),
        "dist".to_string(),
        "build".to_string(),
    ]
}

fn default_include() -> Vec<String> {
    vec!["**/*.md".to_string(), "**/*.markdown".to_string()]
}

impl Default for Config {
    fn default() -> Self {
        Self {
            toc: TocConfig::default(),
            markers: MarkersConfig::default(),
            exclusions: ExclusionsConfig::default(),
            batch: BatchConfig::default(),
        }
    }
}

impl Default for TocConfig {
    fn default() -> Self {
        Self {
            style: default_style(),
            ordered: false,
            indent: default_indent(),
            max_depth: default_max_depth(),
            min_depth: default_min_depth(),
        }
    }
}

impl Default for MarkersConfig {
    fn default() -> Self {
        Self {
            start: default_start_marker(),
            end: default_end_marker(),
        }
    }
}

impl Default for ExclusionsConfig {
    fn default() -> Self {
        Self {
            exclude_text: Vec::new(),
            exclude_dirs: default_exclude_dirs(),
        }
    }
}

impl Default for BatchConfig {
    fn default() -> Self {
        Self {
            include: default_include(),
        }
    }
}

impl Config {
    /// Loads configuration from a TOML file.
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let content = fs::read_to_string(path.as_ref())
            .context("Failed to read config file")?;
        
        let config: Config = toml::from_str(&content)
            .context("Failed to parse config file")?;
        
        Ok(config)
    }

    /// Saves configuration to a TOML file.
    pub fn to_file<P: AsRef<Path>>(&self, path: P) -> Result<()> {
        let content = toml::to_string_pretty(self)
            .context("Failed to serialize config")?;
        
        fs::write(path.as_ref(), content)
            .context("Failed to write config file")?;
        
        Ok(())
    }

    /// Creates a default configuration file.
    pub fn create_default<P: AsRef<Path>>(path: P) -> Result<()> {
        let config = Config::default();
        config.to_file(path)
    }

    /// Parses the style string to TocStyle enum.
    pub fn parse_style(&self) -> TocStyle {
        match self.toc.style.to_lowercase().as_str() {
            "gitlab" => TocStyle::GitLab,
            "custom" => TocStyle::Custom,
            _ => TocStyle::GitHub,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;
    use std::io::Write;

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.toc.style, "github");
        assert_eq!(config.toc.max_depth, 6);
        assert_eq!(config.toc.min_depth, 1);
        assert_eq!(config.markers.start, "<!-- TOC -->");
    }

    #[test]
    fn test_parse_style() {
        let mut config = Config::default();
        
        config.toc.style = "github".to_string();
        assert_eq!(config.parse_style(), TocStyle::GitHub);
        
        config.toc.style = "gitlab".to_string();
        assert_eq!(config.parse_style(), TocStyle::GitLab);
        
        config.toc.style = "custom".to_string();
        assert_eq!(config.parse_style(), TocStyle::Custom);
    }

    #[test]
    fn test_save_and_load_config() {
        let temp_file = NamedTempFile::new().unwrap();
        let config = Config::default();
        
        config.to_file(temp_file.path()).unwrap();
        let loaded = Config::from_file(temp_file.path()).unwrap();
        
        assert_eq!(loaded.toc.style, "github");
        assert_eq!(loaded.toc.max_depth, 6);
    }

    #[test]
    fn test_load_custom_config() {
        let mut temp_file = NamedTempFile::new().unwrap();
        let toml_content = r#"
[toc]
style = "gitlab"
ordered = true
max_depth = 3

[markers]
start = "<!-- START -->"
end = "<!-- END -->"
"#;
        temp_file.write_all(toml_content.as_bytes()).unwrap();
        temp_file.flush().unwrap();
        
        let config = Config::from_file(temp_file.path()).unwrap();
        
        assert_eq!(config.toc.style, "gitlab");
        assert!(config.toc.ordered);
        assert_eq!(config.toc.max_depth, 3);
        assert_eq!(config.markers.start, "<!-- START -->");
    }
}
