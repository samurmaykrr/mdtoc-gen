//! Example: Advanced TOC Generation with Exclusions and Custom Options
//!
//! This example demonstrates advanced features including:
//! - Header exclusion patterns
//! - Custom indentation
//! - Depth limiting
//! - Unicode handling
//! - Special character handling

use mdtoc_gen::generator::{TocGenerator, TocOptions};
use mdtoc_gen::parser::HeaderExtractor;
use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("=== Advanced TOC Generation Example ===\n");

    // Read the complex example file
    let markdown = fs::read_to_string("examples/complex.md")?;
    println!("Processing: examples/complex.md\n");

    // Example 1: Basic extraction
    println!("--- Example 1: Basic Extraction ---\n");
    let extractor = HeaderExtractor::new(6);
    let headers = extractor.extract_headers(&markdown);
    println!("Total headers found: {}\n", headers.len());

    // Example 2: Excluding specific patterns
    println!("--- Example 2: With Exclusions ---\n");
    let mut extractor = HeaderExtractor::new(6);
    extractor.add_exclusion("Duplicate Headers").unwrap();
    extractor.add_exclusion("Conclusion").unwrap();

    let headers = extractor.extract_headers(&markdown);
    println!("Headers after exclusions: {}\n", headers.len());

    let generator = TocGenerator::new(TocOptions::default());
    let toc = generator.generate(&headers);
    println!("{}\n", toc);

    // Example 3: Custom depth and indentation
    println!("--- Example 3: Custom Depth (Max 2) and 4-Space Indent ---\n");
    let extractor = HeaderExtractor::new(2);
    let headers = extractor.extract_headers(&markdown);

    let options = TocOptions::default()
        .with_max_depth(2)
        .with_indent("    ");

    let generator = TocGenerator::new(options);
    let toc = generator.generate(&headers);
    println!("{}\n", toc);

    // Example 4: Ordered lists with min depth
    println!("--- Example 4: Ordered Lists (Start from H2) ---\n");
    let extractor = HeaderExtractor::new(6);
    let headers = extractor.extract_headers(&markdown);

    let options = TocOptions::default()
        .with_ordered(true)
        .with_min_depth(2)
        .with_max_depth(3);

    let generator = TocGenerator::new(options);
    let toc = generator.generate(&headers);
    println!("{}\n", toc);

    // Example 5: Show slug generation for special cases
    println!("--- Example 5: Slug Generation Examples ---\n");
    let special_headers = vec![
        "C++ Programming",
        "Code with `backticks`",
        "Über das Leben",
        "Hello, World!",
        "Question?",
    ];

    for text in special_headers {
        let slug = mdtoc_gen::generate_slug(text);
        println!("  '{}' -> '{}'", text, slug);
    }

    // Example 6: Handling duplicates
    println!("\n--- Example 6: Duplicate Header Handling ---\n");
    let markdown_with_dupes = r#"
# Setup
## Configuration
# Setup
## Configuration
# Setup
"#;

    let extractor = HeaderExtractor::new(6);
    let headers = extractor.extract_headers(markdown_with_dupes);

    for header in &headers {
        println!("  {} (slug: {})", header.text, header.slug);
    }

    // Example 7: Complete TOC with markers
    println!("\n--- Example 7: TOC with HTML Markers ---\n");
    let simple_md = "# Guide\n## Setup\n### Install\n## Usage\n";
    let extractor = HeaderExtractor::new(6);
    let headers = extractor.extract_headers(simple_md);

    let generator = TocGenerator::new(TocOptions::default());
    let toc = generator.generate_with_markers(&headers);
    println!("{}", toc);

    // Example 8: Empty document handling
    println!("--- Example 8: Empty Document ---\n");
    let empty_md = "Just text, no headers.";
    let extractor = HeaderExtractor::new(6);
    let headers = extractor.extract_headers(empty_md);
    println!("Headers found: {}", headers.len());

    if headers.is_empty() {
        println!("  No headers to generate TOC from.\n");
    }

    println!("=== Example Complete ===");

    Ok(())
}
