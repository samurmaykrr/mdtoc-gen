/// Represents a markdown header extracted from a document.
///
/// # Fields
/// * `level` - The heading level (1-6, corresponding to H1-H6)
/// * `text` - The raw text content of the header
/// * `slug` - The URL-safe slug generated from the header text
/// * `line_number` - The line number where the header appears in the document
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Header {
    pub level: usize,
    pub text: String,
    pub slug: String,
    pub line_number: usize,
}

impl Header {
    /// Creates a new Header instance.
    ///
    /// # Arguments
    /// * `level` - The heading level (1-6)
    /// * `text` - The header text content
    /// * `slug` - The URL-safe slug
    /// * `line_number` - The line number in the document
    ///
    /// # Examples
    /// ```
    /// use mdtoc_gen::models::Header;
    ///
    /// let header = Header::new(1, "Introduction".to_string(), "introduction".to_string(), 1);
    /// assert_eq!(header.level, 1);
    /// assert_eq!(header.text, "Introduction");
    /// ```
    pub fn new(level: usize, text: String, slug: String, line_number: usize) -> Self {
        Self {
            level,
            text,
            slug,
            line_number,
        }
    }

    /// Validates that the header level is within the valid range (1-6).
    ///
    /// # Returns
    /// `true` if the level is valid, `false` otherwise
    ///
    /// # Examples
    /// ```
    /// use mdtoc_gen::models::Header;
    ///
    /// let header = Header::new(1, "Test".to_string(), "test".to_string(), 1);
    /// assert!(header.is_valid_level());
    ///
    /// let invalid = Header::new(7, "Test".to_string(), "test".to_string(), 1);
    /// assert!(!invalid.is_valid_level());
    /// ```
    pub fn is_valid_level(&self) -> bool {
        self.level >= 1 && self.level <= 6
    }

    /// Returns the markdown representation of the header.
    ///
    /// # Examples
    /// ```
    /// use mdtoc_gen::models::Header;
    ///
    /// let header = Header::new(2, "Getting Started".to_string(), "getting-started".to_string(), 5);
    /// assert_eq!(header.to_markdown(), "## Getting Started");
    /// ```
    pub fn to_markdown(&self) -> String {
        format!("{} {}", "#".repeat(self.level), self.text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new_header() {
        let header = Header::new(
            1,
            "Introduction".to_string(),
            "introduction".to_string(),
            1,
        );

        assert_eq!(header.level, 1);
        assert_eq!(header.text, "Introduction");
        assert_eq!(header.slug, "introduction");
        assert_eq!(header.line_number, 1);
    }

    #[test]
    fn test_is_valid_level() {
        for level in 1..=6 {
            let header = Header::new(level, "Test".to_string(), "test".to_string(), 1);
            assert!(header.is_valid_level(), "Level {} should be valid", level);
        }

        let invalid_levels = vec![0, 7, 10, 100];
        for level in invalid_levels {
            let header = Header::new(level, "Test".to_string(), "test".to_string(), 1);
            assert!(
                !header.is_valid_level(),
                "Level {} should be invalid",
                level
            );
        }
    }

    #[test]
    fn test_to_markdown() {
        let test_cases = vec![
            (1, "Title", "# Title"),
            (2, "Section", "## Section"),
            (3, "Subsection", "### Subsection"),
            (4, "Deep", "#### Deep"),
            (5, "Deeper", "##### Deeper"),
            (6, "Deepest", "###### Deepest"),
        ];

        for (level, text, expected) in test_cases {
            let header = Header::new(level, text.to_string(), text.to_lowercase(), 1);
            assert_eq!(header.to_markdown(), expected);
        }
    }

    #[test]
    fn test_header_equality() {
        let h1 = Header::new(1, "Test".to_string(), "test".to_string(), 1);
        let h2 = Header::new(1, "Test".to_string(), "test".to_string(), 1);
        let h3 = Header::new(2, "Test".to_string(), "test".to_string(), 1);

        assert_eq!(h1, h2);
        assert_ne!(h1, h3);
    }

    #[test]
    fn test_header_clone() {
        let original = Header::new(2, "Original".to_string(), "original".to_string(), 5);
        let cloned = original.clone();

        assert_eq!(original, cloned);
        assert_eq!(cloned.level, 2);
        assert_eq!(cloned.text, "Original");
    }
}
