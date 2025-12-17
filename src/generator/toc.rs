use crate::models::{Header, Toc};

/// Style options for TOC generation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TocStyle {
    /// GitHub-flavored Markdown style
    GitHub,
    /// GitLab-flavored Markdown style
    GitLab,
    /// Custom style
    Custom,
}

impl Default for TocStyle {
    fn default() -> Self {
        TocStyle::GitHub
    }
}

/// Configuration options for TOC generation.
///
/// # Fields
/// * `style` - The TOC style to use
/// * `indent` - The indentation string (e.g., "  " for 2 spaces, "\t" for tab)
/// * `max_depth` - Maximum header level to include (1-6)
/// * `min_depth` - Minimum header level to include (1-6)
/// * `ordered` - Whether to use numbered (ordered) lists
#[derive(Debug, Clone, PartialEq)]
pub struct TocOptions {
    pub style: TocStyle,
    pub indent: String,
    pub max_depth: usize,
    pub min_depth: usize,
    pub ordered: bool,
}

impl TocOptions {
    /// Creates a new TocOptions with the specified configuration.
    ///
    /// # Examples
    /// ```
    /// use mdtoc_gen::generator::TocOptions;
    /// use mdtoc_gen::generator::TocStyle;
    ///
    /// let options = TocOptions::new()
    ///     .with_style(TocStyle::GitHub)
    ///     .with_max_depth(3)
    ///     .with_indent("  ");
    ///
    /// assert_eq!(options.max_depth, 3);
    /// ```
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the TOC style.
    pub fn with_style(mut self, style: TocStyle) -> Self {
        self.style = style;
        self
    }

    /// Sets the indentation string.
    pub fn with_indent(mut self, indent: &str) -> Self {
        self.indent = indent.to_string();
        self
    }

    /// Sets the maximum depth.
    pub fn with_max_depth(mut self, max_depth: usize) -> Self {
        self.max_depth = max_depth;
        self
    }

    /// Sets the minimum depth.
    pub fn with_min_depth(mut self, min_depth: usize) -> Self {
        self.min_depth = min_depth;
        self
    }

    /// Sets whether to use ordered lists.
    pub fn with_ordered(mut self, ordered: bool) -> Self {
        self.ordered = ordered;
        self
    }
}

impl Default for TocOptions {
    fn default() -> Self {
        Self {
            style: TocStyle::GitHub,
            indent: "  ".to_string(),
            max_depth: 6,
            min_depth: 1,
            ordered: false,
        }
    }
}

/// Generates table of contents from headers.
pub struct TocGenerator {
    options: TocOptions,
}

impl TocGenerator {
    /// Creates a new TOC generator with the specified options.
    ///
    /// # Arguments
    /// * `options` - Configuration options for TOC generation
    ///
    /// # Examples
    /// ```
    /// use mdtoc_gen::generator::{TocGenerator, TocOptions};
    ///
    /// let options = TocOptions::default();
    /// let generator = TocGenerator::new(options);
    /// ```
    pub fn new(options: TocOptions) -> Self {
        Self { options }
    }

    /// Generates a TOC from the provided headers.
    ///
    /// # Flow Diagram
    /// ```text
    /// ┌─────────────────────────────────────────────────────────────────┐
    /// │                    TOC Generation Flow                          │
    /// └─────────────────────────────────────────────────────────────────┘
    ///
    ///   Input: Vec<Header>
    ///     │
    ///     ▼
    ///   ┌───────────────────────────────┐
    ///   │ For each header:              │
    ///   │  1. Check depth filter        │◀───────┐
    ///   │     (min_depth ≤ level ≤      │        │
    ///   │      max_depth)                │        │
    ///   └──────────┬────────────────────┘        │
    ///              │                              │
    ///              ▼                              │
    ///         ┌────────┐                          │
    ///         │Filter? │─ No ────────────────────┘ (Skip header)
    ///         └────┬───┘
    ///              │ Yes
    ///              ▼
    ///   ┌───────────────────────────────┐
    ///   │ Calculate indentation:        │
    ///   │  indent_level =                │
    ///   │    level - min_depth           │
    ///   │  indent =                      │
    ///   │    indent_str × indent_level   │
    ///   └──────────┬────────────────────┘
    ///              │
    ///              ▼
    ///   ┌───────────────────────────────┐
    ///   │ Choose bullet marker:         │
    ///   │  ordered ? "1." : "-"         │
    ///   └──────────┬────────────────────┘
    ///              │
    ///              ▼
    ///   ┌───────────────────────────────┐
    ///   │ Format link:                  │
    ///   │  [text](#slug)                │
    ///   └──────────┬────────────────────┘
    ///              │
    ///              ▼
    ///   ┌───────────────────────────────┐
    ///   │ Build line:                   │
    ///   │  "{indent}{bullet} {link}\n"  │
    ///   └──────────┬────────────────────┘
    ///              │
    ///              ▼
    ///   Append to output string
    ///
    ///   Output: Formatted TOC string
    ///
    /// Example output structure:
    ///   - [H1](#h1)               ← level 1, no indent
    ///     - [H2](#h2)             ← level 2, 2 spaces
    ///       - [H3](#h3)           ← level 3, 4 spaces
    ///     - [H2-2](#h2-2)         ← level 2, 2 spaces
    /// ```
    ///
    /// # Arguments
    /// * `headers` - The headers to include in the TOC
    ///
    /// # Returns
    /// A formatted TOC string
    ///
    /// # Examples
    /// ```
    /// use mdtoc_gen::generator::{TocGenerator, TocOptions};
    /// use mdtoc_gen::models::Header;
    ///
    /// let headers = vec![
    ///     Header::new(1, "Introduction".to_string(), "introduction".to_string(), 1),
    ///     Header::new(2, "Getting Started".to_string(), "getting-started".to_string(), 5),
    /// ];
    ///
    /// let generator = TocGenerator::new(TocOptions::default());
    /// let toc = generator.generate(&headers);
    ///
    /// assert!(toc.contains("Introduction"));
    /// assert!(toc.contains("Getting Started"));
    /// ```
    pub fn generate(&self, headers: &[Header]) -> String {
        let mut toc = String::new();

        for header in headers {
            if header.level < self.options.min_depth || header.level > self.options.max_depth {
                continue;
            }

            let indent_level = header.level.saturating_sub(self.options.min_depth);
            let indent = self.options.indent.repeat(indent_level);

            let bullet = if self.options.ordered { "1." } else { "-" };

            let link = self.format_link(&header.text, &header.slug);

            toc.push_str(&format!("{}{} {}\n", indent, bullet, link));
        }

        toc
    }

    /// Generates a TOC with HTML comment markers.
    ///
    /// # Arguments
    /// * `headers` - The headers to include in the TOC
    ///
    /// # Returns
    /// A formatted TOC string wrapped in `<!-- TOC -->` markers
    ///
    /// # Examples
    /// ```
    /// use mdtoc_gen::generator::{TocGenerator, TocOptions};
    /// use mdtoc_gen::models::Header;
    ///
    /// let headers = vec![
    ///     Header::new(1, "Title".to_string(), "title".to_string(), 1),
    /// ];
    ///
    /// let generator = TocGenerator::new(TocOptions::default());
    /// let toc = generator.generate_with_markers(&headers);
    ///
    /// assert!(toc.starts_with("<!-- TOC -->"));
    /// assert!(toc.ends_with("<!-- /TOC -->\n"));
    /// ```
    pub fn generate_with_markers(&self, headers: &[Header]) -> String {
        let mut result = String::new();
        result.push_str("<!-- TOC -->\n");
        result.push_str(&self.generate(headers));
        result.push_str("<!-- /TOC -->\n");
        result
    }

    /// Generates a complete TOC object.
    ///
    /// # Arguments
    /// * `headers` - The headers to include in the TOC
    ///
    /// # Returns
    /// A `Toc` struct containing the headers and generated content
    pub fn generate_toc(&self, headers: Vec<Header>) -> Toc {
        let content = self.generate(&headers);
        Toc::new(headers, content)
    }

    /// Formats a header as a markdown link.
    ///
    /// # Arguments
    /// * `text` - The link text (header text)
    /// * `slug` - The link target (header slug)
    ///
    /// # Returns
    /// A formatted markdown link
    fn format_link(&self, text: &str, slug: &str) -> String {
        match self.options.style {
            TocStyle::GitHub => format!("[{}](#{})", text, slug),
            TocStyle::GitLab => format!("[{}](#{})", text, slug),
            TocStyle::Custom => format!("[{}](#{})", text, slug),
        }
    }
}

impl Default for TocGenerator {
    fn default() -> Self {
        Self::new(TocOptions::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_headers() -> Vec<Header> {
        vec![
            Header::new(1, "Title".to_string(), "title".to_string(), 1),
            Header::new(2, "Section 1".to_string(), "section-1".to_string(), 3),
            Header::new(3, "Subsection 1.1".to_string(), "subsection-11".to_string(), 5),
            Header::new(2, "Section 2".to_string(), "section-2".to_string(), 10),
        ]
    }

    #[test]
    fn test_toc_options_default() {
        let options = TocOptions::default();
        assert_eq!(options.style, TocStyle::GitHub);
        assert_eq!(options.indent, "  ");
        assert_eq!(options.max_depth, 6);
        assert_eq!(options.min_depth, 1);
        assert!(!options.ordered);
    }

    #[test]
    fn test_toc_options_builder() {
        let options = TocOptions::new()
            .with_style(TocStyle::GitLab)
            .with_max_depth(3)
            .with_indent("    ")
            .with_ordered(true);

        assert_eq!(options.style, TocStyle::GitLab);
        assert_eq!(options.max_depth, 3);
        assert_eq!(options.indent, "    ");
        assert!(options.ordered);
    }

    #[test]
    fn test_generate_basic() {
        let headers = create_test_headers();
        let generator = TocGenerator::new(TocOptions::default());
        let toc = generator.generate(&headers);

        assert!(toc.contains("- [Title](#title)"));
        assert!(toc.contains("- [Section 1](#section-1)"));
        assert!(toc.contains("- [Section 2](#section-2)"));
    }

    #[test]
    fn test_generate_with_indentation() {
        let headers = create_test_headers();
        let generator = TocGenerator::new(TocOptions::default());
        let toc = generator.generate(&headers);

        // Level 2 should be indented by 2 spaces (one level)
        assert!(toc.contains("  - [Section 1](#section-1)"));
        // Level 3 should be indented by 4 spaces (two levels)
        assert!(toc.contains("    - [Subsection 1.1](#subsection-11)"));
    }

    #[test]
    fn test_generate_ordered() {
        let headers = create_test_headers();
        let options = TocOptions::default().with_ordered(true);
        let generator = TocGenerator::new(options);
        let toc = generator.generate(&headers);

        assert!(toc.contains("1. [Title](#title)"));
        assert!(toc.contains("1. [Section 1](#section-1)"));
    }

    #[test]
    fn test_generate_with_max_depth() {
        let headers = create_test_headers();
        let options = TocOptions::default().with_max_depth(2);
        let generator = TocGenerator::new(options);
        let toc = generator.generate(&headers);

        assert!(toc.contains("[Title]"));
        assert!(toc.contains("[Section 1]"));
        assert!(toc.contains("[Section 2]"));
        assert!(!toc.contains("[Subsection 1.1]"));
    }

    #[test]
    fn test_generate_with_min_depth() {
        let headers = create_test_headers();
        let options = TocOptions::default().with_min_depth(2);
        let generator = TocGenerator::new(options);
        let toc = generator.generate(&headers);

        assert!(!toc.contains("[Title]"));
        assert!(toc.contains("[Section 1]"));
        assert!(toc.contains("[Subsection 1.1]"));
    }

    #[test]
    fn test_generate_with_markers() {
        let headers = create_test_headers();
        let generator = TocGenerator::new(TocOptions::default());
        let toc = generator.generate_with_markers(&headers);

        assert!(toc.starts_with("<!-- TOC -->"));
        assert!(toc.ends_with("<!-- /TOC -->\n"));
        assert!(toc.contains("[Title](#title)"));
    }

    #[test]
    fn test_generate_toc() {
        let headers = create_test_headers();
        let generator = TocGenerator::new(TocOptions::default());
        let toc = generator.generate_toc(headers.clone());

        assert_eq!(toc.headers.len(), 4);
        assert!(!toc.content.is_empty());
        assert!(toc.content.contains("[Title](#title)"));
    }

    #[test]
    fn test_generate_empty() {
        let headers: Vec<Header> = Vec::new();
        let generator = TocGenerator::new(TocOptions::default());
        let toc = generator.generate(&headers);

        assert!(toc.is_empty());
    }

    #[test]
    fn test_custom_indent() {
        let headers = vec![
            Header::new(1, "H1".to_string(), "h1".to_string(), 1),
            Header::new(2, "H2".to_string(), "h2".to_string(), 2),
        ];

        let options = TocOptions::default().with_indent("    "); // 4 spaces
        let generator = TocGenerator::new(options);
        let toc = generator.generate(&headers);

        assert!(toc.contains("    - [H2](#h2)"));
    }

    #[test]
    fn test_toc_style_variants() {
        let header = Header::new(1, "Test".to_string(), "test".to_string(), 1);
        
        let github_gen = TocGenerator::new(TocOptions::default().with_style(TocStyle::GitHub));
        let github_toc = github_gen.generate(&[header.clone()]);
        assert!(github_toc.contains("[Test](#test)"));

        let gitlab_gen = TocGenerator::new(TocOptions::default().with_style(TocStyle::GitLab));
        let gitlab_toc = gitlab_gen.generate(&[header.clone()]);
        assert!(gitlab_toc.contains("[Test](#test)"));

        let custom_gen = TocGenerator::new(TocOptions::default().with_style(TocStyle::Custom));
        let custom_toc = custom_gen.generate(&[header]);
        assert!(custom_toc.contains("[Test](#test)"));
    }
}
