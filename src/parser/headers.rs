use crate::models::Header;
use crate::utils::generate_slug;
use pulldown_cmark::{Event, HeadingLevel, Parser, Tag, TagEnd};
use regex::Regex;
use std::collections::HashMap;

/// Extracts headers from markdown content.
///
/// # Fields
/// * `max_depth` - Maximum header level to extract (1-6)
/// * `exclude_patterns` - Regex patterns for headers to exclude
#[derive(Debug, Clone)]
pub struct HeaderExtractor {
    pub max_depth: usize,
    pub exclude_patterns: Vec<Regex>,
}

impl HeaderExtractor {
    /// Creates a new HeaderExtractor with the specified maximum depth.
    ///
    /// # Arguments
    /// * `max_depth` - Maximum header level to extract (1-6)
    ///
    /// # Examples
    /// ```
    /// use mdtoc_gen::parser::HeaderExtractor;
    ///
    /// let extractor = HeaderExtractor::new(3);
    /// assert_eq!(extractor.max_depth, 3);
    /// ```
    pub fn new(max_depth: usize) -> Self {
        Self {
            max_depth,
            exclude_patterns: Vec::new(),
        }
    }

    /// Adds an exclusion pattern for headers to skip.
    ///
    /// # Arguments
    /// * `pattern` - A regex pattern to match against header text
    ///
    /// # Returns
    /// `Ok(())` if the pattern is valid, `Err` otherwise
    ///
    /// # Examples
    /// ```
    /// use mdtoc_gen::parser::HeaderExtractor;
    ///
    /// let mut extractor = HeaderExtractor::new(6);
    /// extractor.add_exclusion("Table of Contents").unwrap();
    /// extractor.add_exclusion("TOC").unwrap();
    /// ```
    pub fn add_exclusion(&mut self, pattern: &str) -> Result<(), regex::Error> {
        let regex = Regex::new(pattern)?;
        self.exclude_patterns.push(regex);
        Ok(())
    }

    /// Extracts headers from markdown text.
    ///
    /// # Parsing Flow Diagram
    /// ```text
    /// ┌─────────────────────────────────────────────────────────────────┐
    /// │               Header Extraction State Machine                    │
    /// └─────────────────────────────────────────────────────────────────┘
    ///
    ///   Input: Markdown string
    ///     │
    ///     ▼
    ///   ┌────────────────────────┐
    ///   │ pulldown_cmark Parser  │
    ///   │ (generates Events)     │
    ///   └────────────┬───────────┘
    ///                │
    ///                ▼
    ///   ┌─────────────────────────────────────────────────────────────┐
    ///   │                    Event Stream Processing                   │
    ///   │                                                              │
    ///   │  State Variables:                                            │
    ///   │    • in_heading: bool       (are we inside a heading?)      │
    ///   │    • current_level: usize   (H1=1, H2=2, ..., H6=6)        │
    ///   │    • current_text: String   (accumulating header text)      │
    ///   │    • line_number: usize     (track position in document)    │
    ///   └─────────────────────────────────────────────────────────────┘
    ///                │
    ///                ▼
    ///   ┌───────────────────────────────────────────────────────────────┐
    ///   │  Event: Start(Heading)                                        │
    ///   │    in_heading = true                                          │
    ///   │    current_level = heading level (1-6)                        │
    ///   │    current_text.clear()                                       │
    ///   └───────────────┬───────────────────────────────────────────────┘
    ///                   │
    ///                   ▼
    ///   ┌───────────────────────────────────────────────────────────────┐
    ///   │  Event: Text | Code (while in_heading)                        │
    ///   │    current_text += text/code                                  │
    ///   │    (accumulate all content within heading)                    │
    ///   └───────────────┬───────────────────────────────────────────────┘
    ///                   │
    ///                   ▼
    ///   ┌───────────────────────────────────────────────────────────────┐
    ///   │  Event: End(Heading)                                          │
    ///   │    ┌──────────────────────────────────────────────┐           │
    ///   │    │ 1. Check: level ≤ max_depth?                │           │
    ///   │    │     ↓ No → Skip                              │           │
    ///   │    │     ↓ Yes                                    │           │
    ///   │    │ 2. Check: matches exclusion pattern?        │           │
    ///   │    │     ↓ Yes → Skip                             │           │
    ///   │    │     ↓ No                                     │           │
    ///   │    │ 3. Generate slug from current_text          │           │
    ///   │    │ 4. Create Header {                          │           │
    ///   │    │      level, text, slug, line_number         │           │
    ///   │    │    }                                         │           │
    ///   │    │ 5. Add to headers vector                    │           │
    ///   │    └──────────────────────────────────────────────┘           │
    ///   │    in_heading = false                                         │
    ///   └───────────────┬───────────────────────────────────────────────┘
    ///                   │
    ///                   ▼
    ///   ┌───────────────────────────────────────────────────────────────┐
    ///   │  All events processed                                         │
    ///   └───────────────┬───────────────────────────────────────────────┘
    ///                   │
    ///                   ▼
    ///   ┌───────────────────────────────────────────────────────────────┐
    ///   │  handle_duplicates(headers)                                   │
    ///   │  ┌─────────────────────────────────────────────────┐          │
    ///   │  │  Track slug counts in HashMap                   │          │
    ///   │  │  For each header:                               │          │
    ///   │  │    if slug seen before:                         │          │
    ///   │  │      slug = "{slug}-{count}"                    │          │
    ///   │  │    count++                                      │          │
    ///   │  └─────────────────────────────────────────────────┘          │
    ///   └───────────────┬───────────────────────────────────────────────┘
    ///                   │
    ///                   ▼
    ///   Output: Vec<Header> with unique slugs
    ///
    /// Example:
    ///   Input:    "# Intro\n## Setup\n## Setup\n"
    ///   Output:   [
    ///               Header{level:1, text:"Intro", slug:"intro", line:1},
    ///               Header{level:2, text:"Setup", slug:"setup", line:2},
    ///               Header{level:2, text:"Setup", slug:"setup-1", line:3}
    ///             ]
    /// ```
    ///
    /// This method:
    /// 1. Parses the markdown using pulldown-cmark
    /// 2. Extracts headers up to max_depth
    /// 3. Filters out headers matching exclusion patterns
    /// 4. Generates slugs for each header
    /// 5. Handles duplicate slugs by appending counters
    ///
    /// # Arguments
    /// * `markdown` - The markdown text to parse
    ///
    /// # Returns
    /// A vector of extracted headers with unique slugs
    ///
    /// # Examples
    /// ```
    /// use mdtoc_gen::parser::HeaderExtractor;
    ///
    /// let markdown = "# Introduction\n\n## Getting Started\n\n### Setup\n";
    /// let extractor = HeaderExtractor::new(6);
    /// let headers = extractor.extract_headers(markdown);
    ///
    /// assert_eq!(headers.len(), 3);
    /// assert_eq!(headers[0].text, "Introduction");
    /// assert_eq!(headers[0].level, 1);
    /// ```
    pub fn extract_headers(&self, markdown: &str) -> Vec<Header> {
        let parser = Parser::new(markdown);
        let mut headers = Vec::new();
        let mut in_heading = false;
        let mut current_level = 0;
        let mut current_text = String::new();
        let mut line_number = 1;

        for event in parser {
            match event {
                Event::Start(Tag::Heading { level, .. }) => {
                    in_heading = true;
                    current_level = match level {
                        HeadingLevel::H1 => 1,
                        HeadingLevel::H2 => 2,
                        HeadingLevel::H3 => 3,
                        HeadingLevel::H4 => 4,
                        HeadingLevel::H5 => 5,
                        HeadingLevel::H6 => 6,
                    };
                    current_text.clear();
                }

                Event::End(TagEnd::Heading(_)) => {
                    if in_heading && current_level <= self.max_depth {
                        let text = current_text.trim().to_string();

                        // Check exclusions
                        let should_exclude = self
                            .exclude_patterns
                            .iter()
                            .any(|pattern| pattern.is_match(&text));

                        if !should_exclude && !text.is_empty() {
                            let slug = generate_slug(&text);
                            headers.push(Header {
                                level: current_level,
                                text,
                                slug,
                                line_number,
                            });
                        }
                    }
                    in_heading = false;
                }

                Event::Text(text) if in_heading => {
                    current_text.push_str(&text);
                }

                Event::Code(code) if in_heading => {
                    current_text.push('`');
                    current_text.push_str(&code);
                    current_text.push('`');
                }

                Event::SoftBreak | Event::HardBreak => {
                    line_number += 1;
                }

                _ => {}
            }
        }

        // Handle duplicate headers
        self.handle_duplicates(headers)
    }

    /// Handles duplicate headers by appending counters to their slugs.
    ///
    /// # Arguments
    /// * `headers` - The headers to process
    ///
    /// # Returns
    /// Headers with unique slugs
    fn handle_duplicates(&self, headers: Vec<Header>) -> Vec<Header> {
        let mut slug_counts: HashMap<String, usize> = HashMap::new();
        let mut result = Vec::new();

        for mut header in headers {
            let count = slug_counts.entry(header.slug.clone()).or_insert(0);

            if *count > 0 {
                header.slug = format!("{}-{}", header.slug, count);
            }

            *count += 1;
            result.push(header);
        }

        result
    }
}

impl Default for HeaderExtractor {
    fn default() -> Self {
        Self::new(6)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_extractor() {
        let extractor = HeaderExtractor::new(3);
        assert_eq!(extractor.max_depth, 3);
        assert!(extractor.exclude_patterns.is_empty());
    }

    #[test]
    fn test_default_extractor() {
        let extractor = HeaderExtractor::default();
        assert_eq!(extractor.max_depth, 6);
    }

    #[test]
    fn test_add_exclusion() {
        let mut extractor = HeaderExtractor::new(6);
        assert!(extractor.add_exclusion("TOC").is_ok());
        assert!(extractor.add_exclusion("Table of Contents").is_ok());
        assert_eq!(extractor.exclude_patterns.len(), 2);

        // Invalid regex should error
        assert!(extractor.add_exclusion("[invalid(regex").is_err());
    }

    #[test]
    fn test_extract_headers_basic() {
        let markdown = "# Title\n\n## Section 1\n\n### Subsection\n\n## Section 2\n";
        let extractor = HeaderExtractor::new(6);
        let headers = extractor.extract_headers(markdown);

        assert_eq!(headers.len(), 4);
        assert_eq!(headers[0].text, "Title");
        assert_eq!(headers[0].level, 1);
        assert_eq!(headers[1].text, "Section 1");
        assert_eq!(headers[1].level, 2);
    }

    #[test]
    fn test_extract_headers_with_max_depth() {
        let markdown = "# H1\n\n## H2\n\n### H3\n\n#### H4\n";
        let extractor = HeaderExtractor::new(2);
        let headers = extractor.extract_headers(markdown);

        assert_eq!(headers.len(), 2);
        assert_eq!(headers[0].level, 1);
        assert_eq!(headers[1].level, 2);
    }

    #[test]
    fn test_extract_headers_with_exclusions() {
        let markdown = "# Introduction\n\n## Table of Contents\n\n## Getting Started\n";
        let mut extractor = HeaderExtractor::new(6);
        extractor.add_exclusion("Table of Contents").unwrap();

        let headers = extractor.extract_headers(markdown);

        assert_eq!(headers.len(), 2);
        assert_eq!(headers[0].text, "Introduction");
        assert_eq!(headers[1].text, "Getting Started");
    }

    #[test]
    fn test_extract_headers_with_code() {
        let markdown = "# Using `code` in headers\n\n## The `main` function\n";
        let extractor = HeaderExtractor::new(6);
        let headers = extractor.extract_headers(markdown);

        assert_eq!(headers.len(), 2);
        assert_eq!(headers[0].text, "Using `code` in headers");
        assert_eq!(headers[1].text, "The `main` function");
    }

    #[test]
    fn test_extract_headers_duplicates() {
        let markdown = "# Introduction\n\n## Introduction\n\n### Introduction\n";
        let extractor = HeaderExtractor::new(6);
        let headers = extractor.extract_headers(markdown);

        assert_eq!(headers.len(), 3);
        assert_eq!(headers[0].slug, "introduction");
        assert_eq!(headers[1].slug, "introduction-1");
        assert_eq!(headers[2].slug, "introduction-2");
    }

    #[test]
    fn test_extract_headers_empty() {
        let markdown = "Just some text without headers.";
        let extractor = HeaderExtractor::new(6);
        let headers = extractor.extract_headers(markdown);

        assert!(headers.is_empty());
    }

    #[test]
    fn test_extract_headers_with_special_chars() {
        let markdown = "# C++ Programming\n\n## Hello, World!\n\n### Question?\n";
        let extractor = HeaderExtractor::new(6);
        let headers = extractor.extract_headers(markdown);

        assert_eq!(headers.len(), 3);
        assert_eq!(headers[0].slug, "c-programming");
        assert_eq!(headers[1].slug, "hello-world");
        assert_eq!(headers[2].slug, "question");
    }

    #[test]
    fn test_extract_headers_unicode() {
        let markdown = "# Über das Leben\n\n## Café\n";
        let extractor = HeaderExtractor::new(6);
        let headers = extractor.extract_headers(markdown);

        assert_eq!(headers.len(), 2);
        assert_eq!(headers[0].text, "Über das Leben");
        assert_eq!(headers[0].slug, "uber-das-leben");
    }

    #[test]
    fn test_handle_duplicates() {
        let extractor = HeaderExtractor::new(6);
        let headers = vec![
            Header::new(1, "Test".to_string(), "test".to_string(), 1),
            Header::new(2, "Test".to_string(), "test".to_string(), 3),
            Header::new(3, "Test".to_string(), "test".to_string(), 5),
        ];

        let result = extractor.handle_duplicates(headers);

        assert_eq!(result[0].slug, "test");
        assert_eq!(result[1].slug, "test-1");
        assert_eq!(result[2].slug, "test-2");
    }
}
