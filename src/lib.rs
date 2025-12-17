//! # mdtoc-gen
//!
//! A fast and flexible Rust library for generating and updating table of contents in Markdown files.
//!
//! ## Architecture Overview
//!
//! ```text
//!                          ┌──────────────────────────────────────┐
//!                          │         User Interface               │
//!                          │  (CLI Commands / Library API)        │
//!                          └────────────┬─────────────────────────┘
//!                                       │
//!                                       ▼
//!                          ┌──────────────────────────────────────┐
//!                          │      FileProcessor                   │
//!                          │  - Orchestrates workflow             │
//!                          │  - Handles file I/O                  │
//!                          │  - Applies configuration             │
//!                          └────────────┬─────────────────────────┘
//!                                       │
//!              ┌────────────────────────┼────────────────────────┐
//!              │                        │                        │
//!              ▼                        ▼                        ▼
//!   ┌──────────────────┐    ┌──────────────────┐    ┌──────────────────┐
//!   │ HeaderExtractor  │    │  TocGenerator    │    │   TocUpdater     │
//!   │  (parser)        │    │  (generator)     │    │   (updater)      │
//!   ├──────────────────┤    ├──────────────────┤    ├──────────────────┤
//!   │ • Parse markdown │    │ • Format entries │    │ • Find markers   │
//!   │ • Extract headers│───▶│ • Apply styles   │───▶│ • Replace TOC    │
//!   │ • Filter by      │    │ • Handle nesting │    │ • Insert new TOC │
//!   │   depth/patterns │    │ • Add markers    │    │ • Preserve text  │
//!   └────────┬─────────┘    └──────────────────┘    └──────────────────┘
//!            │
//!            │ uses
//!            ▼
//!   ┌──────────────────┐
//!   │  Slug Generator  │
//!   │    (utils)       │
//!   ├──────────────────┤
//!   │ • Clean markdown │
//!   │ • Normalize text │
//!   │ • Handle dupes   │
//!   └──────────────────┘
//!
//!   Data Flow:
//!   Markdown Text → Headers → TOC String → Updated Markdown
//! ```
//!
//! ## Features
//!
//! - **Header Parsing**: Support for CommonMark and GitHub Flavored Markdown
//! - **TOC Generation**: Nested list structure with customizable formatting
//! - **Slug Generation**: GitHub-compatible URL slugs with duplicate handling
//! - **Unicode Support**: Full Unicode support in headers and slugs
//!
//! ## Quick Start
//!
//! ```rust
//! use mdtoc_gen::parser::HeaderExtractor;
//! use mdtoc_gen::generator::{TocGenerator, TocOptions};
//!
//! // Extract headers from markdown
//! let markdown = "# Introduction\n\n## Getting Started\n\n### Setup\n";
//! let extractor = HeaderExtractor::new(6);
//! let headers = extractor.extract_headers(markdown);
//!
//! // Generate TOC
//! let generator = TocGenerator::new(TocOptions::default());
//! let toc = generator.generate(&headers);
//!
//! println!("{}", toc);
//! ```

pub mod cli;
pub mod config;
pub mod generator;
pub mod models;
pub mod parser;
pub mod processor;
pub mod updater;
pub mod utils;

pub use generator::{TocGenerator, TocOptions, TocStyle};
pub use models::{Header, Toc};
pub use parser::HeaderExtractor;
pub use updater::TocUpdater;
pub use config::Config;
pub use processor::FileProcessor;
pub use utils::{generate_slug, generate_gitlab_slug, strip_frontmatter};

/// Library version
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_integration_basic() {
        let markdown = r#"# My Document

Some introduction text.

## Section 1

Content here.

### Subsection 1.1

More content.

## Section 2

Final section.
"#;

        // Extract headers
        let extractor = HeaderExtractor::new(6);
        let headers = extractor.extract_headers(markdown);

        assert_eq!(headers.len(), 4);
        assert_eq!(headers[0].text, "My Document");
        assert_eq!(headers[0].level, 1);

        // Generate TOC
        let generator = TocGenerator::new(TocOptions::default());
        let toc = generator.generate(&headers);

        assert!(toc.contains("[My Document](#my-document)"));
        assert!(toc.contains("[Section 1](#section-1)"));
        assert!(toc.contains("[Subsection 1.1](#subsection-11)"));
        assert!(toc.contains("[Section 2](#section-2)"));
    }

    #[test]
    fn test_integration_with_options() {
        let markdown = "# H1\n\n## H2\n\n### H3\n\n#### H4\n";

        let extractor = HeaderExtractor::new(3); // Only up to H3
        let headers = extractor.extract_headers(markdown);

        assert_eq!(headers.len(), 3);

        let options = TocOptions::default()
            .with_max_depth(3)
            .with_ordered(true)
            .with_indent("    ");

        let generator = TocGenerator::new(options);
        let toc = generator.generate(&headers);

        assert!(toc.contains("1. [H1](#h1)"));
        assert!(toc.contains("1. [H2](#h2)"));
    }

    #[test]
    fn test_integration_with_markers() {
        let markdown = "# Title\n\n## Section\n";

        let extractor = HeaderExtractor::new(6);
        let headers = extractor.extract_headers(markdown);

        let generator = TocGenerator::new(TocOptions::default());
        let toc = generator.generate_with_markers(&headers);

        assert!(toc.starts_with("<!-- TOC -->"));
        assert!(toc.ends_with("<!-- /TOC -->\n"));
    }

    #[test]
    fn test_slug_generation() {
        let text = "Hello World";
        let slug = generate_slug(text);
        assert_eq!(slug, "hello-world");

        let text = "C++ Programming";
        let slug = generate_slug(text);
        assert_eq!(slug, "c-programming");
    }
}
