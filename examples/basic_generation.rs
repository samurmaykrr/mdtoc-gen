//! Example: Basic TOC Generation
//!
//! This example demonstrates basic TOC generation from a markdown file.

use mdtoc_gen::generator::{TocGenerator, TocOptions};
use mdtoc_gen::parser::HeaderExtractor;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Basic TOC Generation Example ===\n");

    // Read the simple example file
    let markdown = fs::read_to_string("examples/simple.md")?;
    println!("Processing: examples/simple.md\n");

    // Extract headers
    let extractor = HeaderExtractor::new(6);
    let headers = extractor.extract_headers(&markdown);

    println!("Found {} headers:\n", headers.len());
    for header in &headers {
        println!(
            "  {}Level {}: {}",
            "  ".repeat(header.level - 1),
            header.level,
            header.text
        );
    }

    // Generate TOC with default options
    println!("\n=== Generated TOC (Default Options) ===\n");
    let generator = TocGenerator::new(TocOptions::default());
    let toc = generator.generate(&headers);
    println!("{}", toc);

    // Generate TOC with ordered lists
    println!("\n=== Generated TOC (Ordered Lists) ===\n");
    let options = TocOptions::default().with_ordered(true);
    let generator = TocGenerator::new(options);
    let toc = generator.generate(&headers);
    println!("{}", toc);

    // Generate TOC with max depth 2
    println!("\n=== Generated TOC (Max Depth 2) ===\n");
    let options = TocOptions::default().with_max_depth(2);
    let generator = TocGenerator::new(options);
    let toc = generator.generate(&headers);
    println!("{}", toc);

    // Generate TOC with markers
    println!("\n=== Generated TOC (With Markers) ===\n");
    let generator = TocGenerator::new(TocOptions::default());
    let toc = generator.generate_with_markers(&headers);
    println!("{}", toc);

    Ok(())
}
