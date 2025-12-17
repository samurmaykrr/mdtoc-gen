use crate::generator::{TocGenerator, TocOptions};
use crate::parser::HeaderExtractor;
use crate::utils::strip_frontmatter;
use anyhow::{Result, Context};
use std::fs;
use std::path::PathBuf;

pub fn run(
    file: PathBuf,
    max_depth: usize,
    min_depth: usize,
    ordered: bool,
    indent: usize,
    no_markers: bool,
) -> Result<()> {
    // Read file
    let content = fs::read_to_string(&file)
        .context("Failed to read file")?;

    // Extract headers (strip frontmatter first)
    let content_without_frontmatter = strip_frontmatter(&content);
    let extractor = HeaderExtractor::new(max_depth);
    let headers = extractor.extract_headers(content_without_frontmatter);

    if headers.is_empty() {
        println!("No headers found in file.");
        return Ok(());
    }

    // Generate TOC
    let indent_str = " ".repeat(indent);
    let options = TocOptions::default()
        .with_max_depth(max_depth)
        .with_min_depth(min_depth)
        .with_ordered(ordered)
        .with_indent(&indent_str);

    let generator = TocGenerator::new(options);
    
    let toc = if no_markers {
        generator.generate(&headers)
    } else {
        generator.generate_with_markers(&headers)
    };

    // Print to stdout
    print!("{}", toc);

    Ok(())
}
