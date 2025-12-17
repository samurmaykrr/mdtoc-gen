use crate::config::Config;
use crate::generator::{TocGenerator, TocOptions};
use crate::parser::HeaderExtractor;
use crate::updater::TocUpdater;
use crate::utils::strip_frontmatter;
use anyhow::{Result, Context};
use std::fs;
use std::path::Path;

/// Result of processing a single file.
#[derive(Debug, Clone)]
pub struct ProcessResult {
    pub path: String,
    pub updated: bool,
    pub headers_found: usize,
    pub success: bool,
    pub error: Option<String>,
}

/// Processes a single markdown file.
pub struct FileProcessor {
    config: Config,
}

impl FileProcessor {
    /// Creates a new file processor with the given configuration.
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    /// Processes a single file and updates its TOC.
    ///
    /// # Arguments
    /// * `path` - Path to the markdown file
    /// * `dry_run` - If true, don't actually write changes
    ///
    /// # Returns
    /// ProcessResult with information about what was done
    pub fn process<P: AsRef<Path>>(&self, path: P, dry_run: bool) -> ProcessResult {
        let path_str = path.as_ref().display().to_string();
        
        match self.process_internal(path.as_ref(), dry_run) {
            Ok(result) => result,
            Err(e) => ProcessResult {
                path: path_str,
                updated: false,
                headers_found: 0,
                success: false,
                error: Some(e.to_string()),
            },
        }
    }

    fn process_internal(&self, path: &Path, dry_run: bool) -> Result<ProcessResult> {
        let path_str = path.display().to_string();
        
        // Read file
        let content = fs::read_to_string(path)
            .context("Failed to read file")?;

        // Extract headers (strip frontmatter first)
        let content_without_frontmatter = strip_frontmatter(&content);
        let mut extractor = HeaderExtractor::new(self.config.toc.max_depth);
        
        // Add exclusion patterns
        for pattern in &self.config.exclusions.exclude_text {
            extractor.add_exclusion(pattern)
                .context(format!("Invalid exclusion pattern: {}", pattern))?;
        }
        
        let headers = extractor.extract_headers(content_without_frontmatter);
        let headers_count = headers.len();

        // Generate TOC
        let options = TocOptions::default()
            .with_style(self.config.parse_style())
            .with_max_depth(self.config.toc.max_depth)
            .with_min_depth(self.config.toc.min_depth)
            .with_indent(&self.config.toc.indent)
            .with_ordered(self.config.toc.ordered);

        let generator = TocGenerator::new(options);
        let toc = generator.generate_with_markers(&headers);

        // Update content
        let updater = TocUpdater::new();
        let needs_update = updater.needs_update(&content, &toc)?;

        if needs_update && !dry_run {
            let updated_content = updater.update(&content, &toc)?;
            fs::write(path, updated_content)
                .context("Failed to write updated file")?;
        }

        Ok(ProcessResult {
            path: path_str,
            updated: needs_update && !dry_run,
            headers_found: headers_count,
            success: true,
            error: None,
        })
    }

    /// Checks if a file needs TOC update without modifying it.
    pub fn check<P: AsRef<Path>>(&self, path: P) -> Result<bool> {
        let content = fs::read_to_string(path.as_ref())
            .context("Failed to read file")?;

        let content_without_frontmatter = strip_frontmatter(&content);
        let mut extractor = HeaderExtractor::new(self.config.toc.max_depth);
        for pattern in &self.config.exclusions.exclude_text {
            extractor.add_exclusion(pattern)?;
        }
        
        let headers = extractor.extract_headers(content_without_frontmatter);

        let options = TocOptions::default()
            .with_style(self.config.parse_style())
            .with_max_depth(self.config.toc.max_depth)
            .with_min_depth(self.config.toc.min_depth)
            .with_indent(&self.config.toc.indent)
            .with_ordered(self.config.toc.ordered);

        let generator = TocGenerator::new(options);
        let toc = generator.generate_with_markers(&headers);

        let updater = TocUpdater::new();
        updater.needs_update(&content, &toc)
    }
}

impl Default for FileProcessor {
    fn default() -> Self {
        Self::new(Config::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;
    use std::io::Write;

    #[test]
    fn test_process_file() {
        let mut temp_file = NamedTempFile::new().unwrap();
        let content = "# Title\n\n## Section 1\n\n## Section 2\n";
        temp_file.write_all(content.as_bytes()).unwrap();
        temp_file.flush().unwrap();

        let processor = FileProcessor::default();
        let result = processor.process(temp_file.path(), false);

        assert!(result.success);
        assert!(result.updated);
        assert_eq!(result.headers_found, 3);

        // Verify file was updated
        let updated_content = fs::read_to_string(temp_file.path()).unwrap();
        assert!(updated_content.contains("<!-- TOC -->"));
        assert!(updated_content.contains("[Title](#title)"));
    }

    #[test]
    fn test_process_file_dry_run() {
        let mut temp_file = NamedTempFile::new().unwrap();
        let content = "# Title\n\n## Section\n";
        temp_file.write_all(content.as_bytes()).unwrap();
        temp_file.flush().unwrap();

        let original_content = fs::read_to_string(temp_file.path()).unwrap();

        let processor = FileProcessor::default();
        let result = processor.process(temp_file.path(), true);

        assert!(result.success);
        assert!(!result.updated); // Should not be updated in dry run

        // Verify file was NOT modified
        let current_content = fs::read_to_string(temp_file.path()).unwrap();
        assert_eq!(original_content, current_content);
    }

    #[test]
    fn test_check_needs_update() {
        let mut temp_file = NamedTempFile::new().unwrap();
        let content = "# Title\n\n## Section\n";
        temp_file.write_all(content.as_bytes()).unwrap();
        temp_file.flush().unwrap();

        let processor = FileProcessor::default();
        
        // Should need update (no TOC present)
        assert!(processor.check(temp_file.path()).unwrap());

        // Add TOC
        processor.process(temp_file.path(), false);

        // Should not need update now
        assert!(!processor.check(temp_file.path()).unwrap());
    }

    #[test]
    fn test_process_with_exclusions() {
        let mut temp_file = NamedTempFile::new().unwrap();
        let content = "# Title\n\n## TOC\n\n## Introduction\n";
        temp_file.write_all(content.as_bytes()).unwrap();
        temp_file.flush().unwrap();

        let mut config = Config::default();
        config.exclusions.exclude_text.push("^TOC$".to_string());

        let processor = FileProcessor::new(config);
        let result = processor.process(temp_file.path(), false);

        assert!(result.success);
        
        let updated_content = fs::read_to_string(temp_file.path()).unwrap();
        // Should not include "TOC" header in TOC
        let toc_section = updated_content
            .split("<!-- /TOC -->")
            .next()
            .unwrap();
        assert!(!toc_section.contains("[TOC]"));
    }
}
