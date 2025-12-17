pub mod marker;

pub use marker::TocMarkers;

use crate::updater::marker::{find_toc_markers, has_toc_markers};
use anyhow::{Result, Context};

/// Updates markdown content with a new TOC.
pub struct TocUpdater {
    markers: TocMarkers,
}

impl TocUpdater {
    /// Creates a new TocUpdater with default markers.
    pub fn new() -> Self {
        Self {
            markers: TocMarkers::default(),
        }
    }

    /// Creates a new TocUpdater with custom markers.
    pub fn with_markers(markers: TocMarkers) -> Self {
        Self { markers }
    }

    /// Updates or inserts TOC in markdown content.
    ///
    /// # Arguments
    /// * `content` - The markdown content
    /// * `toc` - The new TOC content (with markers)
    ///
    /// # Returns
    /// Updated content with TOC inserted or replaced
    pub fn update(&self, content: &str, toc: &str) -> Result<String> {
        if has_toc_markers(content, &self.markers) {
            self.replace_toc(content, toc)
        } else {
            self.insert_toc(content, toc)
        }
    }

    /// Replaces existing TOC between markers.
    fn replace_toc(&self, content: &str, toc: &str) -> Result<String> {
        let (start, end) = find_toc_markers(content, &self.markers)
            .context("Failed to find TOC markers")?;

        let before = &content[..start];
        let after = &content[end..];
        
        Ok(format!("{}{}{}", before, toc, after))
    }

    /// Inserts TOC at the beginning of the document (after frontmatter if present).
    fn insert_toc(&self, content: &str, toc: &str) -> Result<String> {
        let insert_pos = self.find_insert_position(content);
        let before = &content[..insert_pos];
        let after = &content[insert_pos..];
        
        // Ensure we have a blank line between TOC and content
        let separator = if !after.starts_with('\n') { "\n" } else { "" };
        Ok(format!("{}{}{}{}", before, toc, separator, after))
    }

    /// Finds the best position to insert TOC.
    ///
    /// Skips YAML frontmatter if present, otherwise inserts at the beginning.
    fn find_insert_position(&self, content: &str) -> usize {
        // Check for YAML frontmatter
        if content.starts_with("---") {
            if let Some(end) = content[3..].find("\n---\n") {
                // Position after the closing "---\n"
                // end is relative to position 3, so add 3 back
                // then add 5 for "\n---\n"
                return end + 3 + 5;
            }
        }
        
        0 // Insert at beginning
    }

    /// Checks if TOC needs updating.
    ///
    /// # Returns
    /// `true` if TOC is missing or different from expected
    pub fn needs_update(&self, content: &str, expected_toc: &str) -> Result<bool> {
        if !has_toc_markers(content, &self.markers) {
            return Ok(true); // TOC not present
        }

        let (start, end) = find_toc_markers(content, &self.markers)
            .context("Failed to find TOC markers")?;
        
        let current_toc = &content[start..end];
        Ok(current_toc != expected_toc)
    }

    /// Checks if content has TOC markers.
    pub fn has_toc(&self, content: &str) -> bool {
        has_toc_markers(content, &self.markers)
    }
}

impl Default for TocUpdater {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_replace_existing_toc() {
        let content = r#"# Title

<!-- TOC -->
- [Old](#old)
<!-- /TOC -->

## Section"#;

        let new_toc = "<!-- TOC -->\n- [New](#new)\n<!-- /TOC -->";
        let updater = TocUpdater::new();
        
        let result = updater.update(content, new_toc).unwrap();
        
        assert!(result.contains("- [New](#new)"));
        assert!(!result.contains("- [Old](#old)"));
    }

    #[test]
    fn test_insert_new_toc() {
        let content = r#"# Title

## Section"#;

        let new_toc = "<!-- TOC -->\n- [Title](#title)\n<!-- /TOC -->";
        let updater = TocUpdater::new();
        
        let result = updater.update(content, new_toc).unwrap();
        
        assert!(result.starts_with("<!-- TOC -->"));
        assert!(result.contains("- [Title](#title)"));
    }

    #[test]
    fn test_insert_after_frontmatter() {
        let content = r#"---
title: My Document
---

# Title"#;

        let new_toc = "<!-- TOC -->\n- [Title](#title)\n<!-- /TOC -->\n";
        let updater = TocUpdater::new();
        
        let result = updater.update(content, new_toc).unwrap();
        
        assert!(result.starts_with("---\ntitle: My Document\n---\n"));
        assert!(result.contains("<!-- TOC -->"));
    }

    #[test]
    fn test_needs_update_missing_toc() {
        let content = "# Title\n## Section";
        let toc = "<!-- TOC -->\n- [Title](#title)\n<!-- /TOC -->";
        let updater = TocUpdater::new();
        
        assert!(updater.needs_update(content, toc).unwrap());
    }

    #[test]
    fn test_needs_update_different_toc() {
        let content = "# Title\n\n<!-- TOC -->\n- [Old](#old)\n<!-- /TOC -->";
        let new_toc = "<!-- TOC -->\n- [New](#new)\n<!-- /TOC -->";
        let updater = TocUpdater::new();
        
        assert!(updater.needs_update(content, new_toc).unwrap());
    }

    #[test]
    fn test_needs_update_same_toc() {
        let toc = "<!-- TOC -->\n- [Title](#title)\n<!-- /TOC -->";
        let content = format!("# Title\n\n{}", toc);
        let updater = TocUpdater::new();
        
        assert!(!updater.needs_update(&content, toc).unwrap());
    }

    #[test]
    fn test_has_toc() {
        let updater = TocUpdater::new();
        
        let with_toc = "<!-- TOC -->\n<!-- /TOC -->";
        assert!(updater.has_toc(with_toc));
        
        let without_toc = "# Title";
        assert!(!updater.has_toc(without_toc));
    }

    #[test]
    fn test_custom_markers() {
        let content = "# Title\n\n[[TOC]]\n- [Old](#old)\n[[/TOC]]";
        let new_toc = "[[TOC]]\n- [New](#new)\n[[/TOC]]";
        
        let markers = TocMarkers::new("[[TOC]]".to_string(), "[[/TOC]]".to_string());
        let updater = TocUpdater::with_markers(markers);
        
        let result = updater.update(content, new_toc).unwrap();
        
        assert!(result.contains("- [New](#new)"));
        assert!(!result.contains("- [Old](#old)"));
    }
}
