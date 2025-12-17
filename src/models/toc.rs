use crate::models::Header;

/// Represents a Table of Contents for a markdown document.
///
/// # Fields
/// * `headers` - The list of headers to include in the TOC
/// * `content` - The generated TOC content as a string
#[derive(Debug, Clone, PartialEq)]
pub struct Toc {
    pub headers: Vec<Header>,
    pub content: String,
}

impl Toc {
    /// Creates a new TOC instance.
    ///
    /// # Arguments
    /// * `headers` - The headers to include in the TOC
    /// * `content` - The formatted TOC content
    ///
    /// # Examples
    /// ```
    /// use mdtoc_gen::models::{Toc, Header};
    ///
    /// let headers = vec![
    ///     Header::new(1, "Introduction".to_string(), "introduction".to_string(), 1),
    /// ];
    /// let toc = Toc::new(headers, "- [Introduction](#introduction)\n".to_string());
    /// assert_eq!(toc.headers.len(), 1);
    /// ```
    pub fn new(headers: Vec<Header>, content: String) -> Self {
        Self { headers, content }
    }

    /// Creates an empty TOC.
    ///
    /// # Examples
    /// ```
    /// use mdtoc_gen::models::Toc;
    ///
    /// let toc = Toc::empty();
    /// assert!(toc.is_empty());
    /// ```
    pub fn empty() -> Self {
        Self {
            headers: Vec::new(),
            content: String::new(),
        }
    }

    /// Checks if the TOC is empty (contains no headers).
    ///
    /// # Returns
    /// `true` if the TOC contains no headers, `false` otherwise
    ///
    /// # Examples
    /// ```
    /// use mdtoc_gen::models::Toc;
    ///
    /// let empty = Toc::empty();
    /// assert!(empty.is_empty());
    /// ```
    pub fn is_empty(&self) -> bool {
        self.headers.is_empty()
    }

    /// Returns the number of headers in the TOC.
    ///
    /// # Examples
    /// ```
    /// use mdtoc_gen::models::{Toc, Header};
    ///
    /// let headers = vec![
    ///     Header::new(1, "One".to_string(), "one".to_string(), 1),
    ///     Header::new(2, "Two".to_string(), "two".to_string(), 2),
    /// ];
    /// let toc = Toc::new(headers, String::new());
    /// assert_eq!(toc.len(), 2);
    /// ```
    pub fn len(&self) -> usize {
        self.headers.len()
    }

    /// Filters headers by maximum depth level.
    ///
    /// # Arguments
    /// * `max_depth` - The maximum header level to include (1-6)
    ///
    /// # Returns
    /// A new TOC with headers filtered by depth
    ///
    /// # Examples
    /// ```
    /// use mdtoc_gen::models::{Toc, Header};
    ///
    /// let headers = vec![
    ///     Header::new(1, "H1".to_string(), "h1".to_string(), 1),
    ///     Header::new(2, "H2".to_string(), "h2".to_string(), 2),
    ///     Header::new(3, "H3".to_string(), "h3".to_string(), 3),
    /// ];
    /// let toc = Toc::new(headers, String::new());
    /// let filtered = toc.filter_by_depth(2);
    /// assert_eq!(filtered.len(), 2);
    /// ```
    pub fn filter_by_depth(&self, max_depth: usize) -> Self {
        let filtered_headers: Vec<Header> = self
            .headers
            .iter()
            .filter(|h| h.level <= max_depth)
            .cloned()
            .collect();

        Self {
            headers: filtered_headers,
            content: self.content.clone(),
        }
    }

    /// Returns a reference to the headers.
    pub fn headers(&self) -> &[Header] {
        &self.headers
    }

    /// Returns the TOC content as a string.
    pub fn content(&self) -> &str {
        &self.content
    }

    /// Updates the content of the TOC.
    ///
    /// # Arguments
    /// * `content` - The new content string
    pub fn set_content(&mut self, content: String) {
        self.content = content;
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
    fn test_new_toc() {
        let headers = create_test_headers();
        let content = "- [Title](#title)\n";
        let toc = Toc::new(headers.clone(), content.to_string());

        assert_eq!(toc.headers.len(), 4);
        assert_eq!(toc.content, content);
    }

    #[test]
    fn test_empty_toc() {
        let toc = Toc::empty();

        assert!(toc.is_empty());
        assert_eq!(toc.len(), 0);
        assert_eq!(toc.content, "");
    }

    #[test]
    fn test_is_empty() {
        let empty = Toc::empty();
        assert!(empty.is_empty());

        let non_empty = Toc::new(create_test_headers(), String::new());
        assert!(!non_empty.is_empty());
    }

    #[test]
    fn test_len() {
        let toc = Toc::new(create_test_headers(), String::new());
        assert_eq!(toc.len(), 4);

        let empty = Toc::empty();
        assert_eq!(empty.len(), 0);
    }

    #[test]
    fn test_filter_by_depth() {
        let toc = Toc::new(create_test_headers(), String::new());

        let filtered_1 = toc.filter_by_depth(1);
        assert_eq!(filtered_1.len(), 1);
        assert_eq!(filtered_1.headers[0].level, 1);

        let filtered_2 = toc.filter_by_depth(2);
        assert_eq!(filtered_2.len(), 3);

        let filtered_3 = toc.filter_by_depth(3);
        assert_eq!(filtered_3.len(), 4);

        let filtered_6 = toc.filter_by_depth(6);
        assert_eq!(filtered_6.len(), 4);
    }

    #[test]
    fn test_headers() {
        let headers = create_test_headers();
        let toc = Toc::new(headers.clone(), String::new());

        let toc_headers = toc.headers();
        assert_eq!(toc_headers.len(), 4);
        assert_eq!(toc_headers[0].text, "Title");
    }

    #[test]
    fn test_content() {
        let content = "Test content";
        let toc = Toc::new(Vec::new(), content.to_string());

        assert_eq!(toc.content(), content);
    }

    #[test]
    fn test_set_content() {
        let mut toc = Toc::new(Vec::new(), "Old content".to_string());
        toc.set_content("New content".to_string());

        assert_eq!(toc.content(), "New content");
    }

    #[test]
    fn test_toc_equality() {
        let headers = create_test_headers();
        let toc1 = Toc::new(headers.clone(), "content".to_string());
        let toc2 = Toc::new(headers.clone(), "content".to_string());
        let toc3 = Toc::new(headers, "different".to_string());

        assert_eq!(toc1, toc2);
        assert_ne!(toc1, toc3);
    }

    #[test]
    fn test_toc_clone() {
        let original = Toc::new(create_test_headers(), "content".to_string());
        let cloned = original.clone();

        assert_eq!(original, cloned);
        assert_eq!(cloned.len(), 4);
    }
}
