//! Integration tests for TOC generation

use mdtoc_gen::generator::{TocGenerator, TocOptions, TocStyle};
use mdtoc_gen::parser::HeaderExtractor;
use mdtoc_gen::models::Header;

#[test]
fn test_generate_simple_toc() {
    let markdown = r#"# Title

## Section 1

### Subsection 1.1

## Section 2
"#;

    let extractor = HeaderExtractor::new(6);
    let headers = extractor.extract_headers(markdown);

    let generator = TocGenerator::new(TocOptions::default());
    let toc = generator.generate(&headers);

    assert!(toc.contains("- [Title](#title)"));
    assert!(toc.contains("  - [Section 1](#section-1)"));
    assert!(toc.contains("    - [Subsection 1.1](#subsection-11)"));
    assert!(toc.contains("  - [Section 2](#section-2)"));
}

#[test]
fn test_generate_toc_with_code() {
    let markdown = r#"# Using `HashMap`

## The `main` Function

### `std::collections`
"#;

    let extractor = HeaderExtractor::new(6);
    let headers = extractor.extract_headers(markdown);

    assert_eq!(headers.len(), 3);
    assert_eq!(headers[0].text, "Using `HashMap`");
    assert_eq!(headers[0].slug, "using-hashmap");

    let generator = TocGenerator::new(TocOptions::default());
    let toc = generator.generate(&headers);

    assert!(toc.contains("[Using `HashMap`](#using-hashmap)"));
    assert!(toc.contains("[The `main` Function](#the-main-function)"));
}

#[test]
fn test_generate_toc_with_duplicates() {
    let markdown = r#"# Introduction

## Setup

## Introduction

### Setup
"#;

    let extractor = HeaderExtractor::new(6);
    let headers = extractor.extract_headers(markdown);

    assert_eq!(headers.len(), 4);
    assert_eq!(headers[0].slug, "introduction");
    assert_eq!(headers[1].slug, "setup");
    assert_eq!(headers[2].slug, "introduction-1");
    assert_eq!(headers[3].slug, "setup-1");

    let generator = TocGenerator::new(TocOptions::default());
    let toc = generator.generate(&headers);

    assert!(toc.contains("[Introduction](#introduction)"));
    assert!(toc.contains("[Introduction](#introduction-1)"));
    assert!(toc.contains("[Setup](#setup)"));
    assert!(toc.contains("[Setup](#setup-1)"));
}

#[test]
fn test_generate_toc_with_unicode() {
    let markdown = r#"# Über das Leben

## Café

## 日本語
"#;

    let extractor = HeaderExtractor::new(6);
    let headers = extractor.extract_headers(markdown);

    assert_eq!(headers.len(), 3);
    assert_eq!(headers[0].text, "Über das Leben");
    assert_eq!(headers[0].slug, "uber-das-leben");
    assert_eq!(headers[1].slug, "cafe");

    let generator = TocGenerator::new(TocOptions::default());
    let toc = generator.generate(&headers);

    assert!(toc.contains("[Über das Leben](#uber-das-leben)"));
    assert!(toc.contains("[Café](#cafe)"));
}

#[test]
fn test_generate_toc_with_special_chars() {
    let markdown = r#"# C++ Programming

## Hello, World!

### Question?

#### Answer!
"#;

    let extractor = HeaderExtractor::new(6);
    let headers = extractor.extract_headers(markdown);

    assert_eq!(headers.len(), 4);
    assert_eq!(headers[0].slug, "c-programming");
    assert_eq!(headers[1].slug, "hello-world");
    assert_eq!(headers[2].slug, "question");
    assert_eq!(headers[3].slug, "answer");
}

#[test]
fn test_generate_toc_with_max_depth() {
    let markdown = r#"# H1
## H2
### H3
#### H4
##### H5
###### H6
"#;

    let extractor = HeaderExtractor::new(3);
    let headers = extractor.extract_headers(markdown);

    assert_eq!(headers.len(), 3);

    let generator = TocGenerator::new(TocOptions::default());
    let toc = generator.generate(&headers);

    assert!(toc.contains("[H1](#h1)"));
    assert!(toc.contains("[H2](#h2)"));
    assert!(toc.contains("[H3](#h3)"));
    assert!(!toc.contains("[H4]"));
}

#[test]
fn test_generate_toc_ordered() {
    let markdown = r#"# First
## Second
### Third
"#;

    let extractor = HeaderExtractor::new(6);
    let headers = extractor.extract_headers(markdown);

    let options = TocOptions::default().with_ordered(true);
    let generator = TocGenerator::new(options);
    let toc = generator.generate(&headers);

    assert!(toc.contains("1. [First](#first)"));
    assert!(toc.contains("  1. [Second](#second)"));
    assert!(toc.contains("    1. [Third](#third)"));
}

#[test]
fn test_generate_toc_with_custom_indent() {
    let markdown = r#"# Level 1
## Level 2
"#;

    let extractor = HeaderExtractor::new(6);
    let headers = extractor.extract_headers(markdown);

    let options = TocOptions::default().with_indent("    "); // 4 spaces
    let generator = TocGenerator::new(options);
    let toc = generator.generate(&headers);

    assert!(toc.contains("- [Level 1](#level-1)"));
    assert!(toc.contains("    - [Level 2](#level-2)"));
}

#[test]
fn test_generate_toc_with_exclusions() {
    let markdown = r#"# Title

## Table of Contents

## Introduction

## TOC

## Content
"#;

    let mut extractor = HeaderExtractor::new(6);
    extractor.add_exclusion("^Table of Contents$").unwrap();
    extractor.add_exclusion("^TOC$").unwrap();

    let headers = extractor.extract_headers(markdown);

    assert_eq!(headers.len(), 3);
    assert!(headers.iter().all(|h| h.text != "Table of Contents"));
    assert!(headers.iter().all(|h| h.text != "TOC"));
}

#[test]
fn test_generate_toc_with_markers() {
    let markdown = r#"# Test
"#;

    let extractor = HeaderExtractor::new(6);
    let headers = extractor.extract_headers(markdown);

    let generator = TocGenerator::new(TocOptions::default());
    let toc = generator.generate_with_markers(&headers);

    assert!(toc.starts_with("<!-- TOC -->"));
    assert!(toc.contains("[Test](#test)"));
    assert!(toc.ends_with("<!-- /TOC -->\n"));
}

#[test]
fn test_empty_markdown() {
    let markdown = "Just some text without any headers.";

    let extractor = HeaderExtractor::new(6);
    let headers = extractor.extract_headers(markdown);

    assert!(headers.is_empty());

    let generator = TocGenerator::new(TocOptions::default());
    let toc = generator.generate(&headers);

    assert_eq!(toc, "");
}

#[test]
fn test_toc_with_min_depth() {
    let markdown = r#"# H1
## H2
### H3
"#;

    let extractor = HeaderExtractor::new(6);
    let headers = extractor.extract_headers(markdown);

    let options = TocOptions::default().with_min_depth(2);
    let generator = TocGenerator::new(options);
    let toc = generator.generate(&headers);

    assert!(!toc.contains("[H1]"));
    assert!(toc.contains("- [H2](#h2)"));
    assert!(toc.contains("  - [H3](#h3)"));
}

#[test]
fn test_complex_nested_structure() {
    let markdown = r#"# Root

Text content.

## Branch 1

### Leaf 1.1

#### Deep 1.1.1

### Leaf 1.2

## Branch 2

### Leaf 2.1

## Branch 3
"#;

    let extractor = HeaderExtractor::new(6);
    let headers = extractor.extract_headers(markdown);

    assert_eq!(headers.len(), 8);

    let generator = TocGenerator::new(TocOptions::default());
    let toc = generator.generate(&headers);

    assert!(toc.contains("- [Root](#root)"));
    assert!(toc.contains("  - [Branch 1](#branch-1)"));
    assert!(toc.contains("    - [Leaf 1.1](#leaf-11)"));
    assert!(toc.contains("      - [Deep 1.1.1](#deep-111)"));
}

#[test]
fn test_headers_with_links() {
    let markdown = r#"# [Link Text](https://example.com)

## See [Documentation](docs.md)
"#;

    let extractor = HeaderExtractor::new(6);
    let headers = extractor.extract_headers(markdown);

    // The markdown parser handles this - we get the link text
    assert_eq!(headers.len(), 2);
}

#[test]
fn test_headers_with_emphasis() {
    let markdown = r#"# **Bold Header**

## *Italic Header*

### ***Bold Italic***
"#;

    let extractor = HeaderExtractor::new(6);
    let headers = extractor.extract_headers(markdown);

    assert_eq!(headers.len(), 3);
    // pulldown-cmark preserves emphasis in text
    assert!(headers[0].text.contains("Bold Header"));
}

#[test]
fn test_consecutive_headers() {
    let markdown = r#"# One
## Two
### Three
#### Four
##### Five
###### Six
"#;

    let extractor = HeaderExtractor::new(6);
    let headers = extractor.extract_headers(markdown);

    assert_eq!(headers.len(), 6);
    for (i, header) in headers.iter().enumerate() {
        assert_eq!(header.level, i + 1);
    }
}
