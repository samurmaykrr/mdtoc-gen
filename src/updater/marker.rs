/// Represents TOC markers in markdown content.
#[derive(Debug, Clone, PartialEq)]
pub struct TocMarkers {
    pub start: String,
    pub end: String,
}

impl TocMarkers {
    /// Creates new TOC markers with custom strings.
    pub fn new(start: String, end: String) -> Self {
        Self { start, end }
    }

    /// Creates default HTML comment markers.
    pub fn default_markers() -> Self {
        Self {
            start: "<!-- TOC -->".to_string(),
            end: "<!-- /TOC -->".to_string(),
        }
    }
}

impl Default for TocMarkers {
    fn default() -> Self {
        Self::default_markers()
    }
}

/// Finds the position of TOC markers in content.
///
/// # Arguments
/// * `content` - The markdown content to search
/// * `markers` - The markers to look for
///
/// # Returns
/// `Some((start_pos, end_pos))` if both markers are found, `None` otherwise
/// The end_pos includes a trailing newline after the end marker if present.
pub fn find_toc_markers(content: &str, markers: &TocMarkers) -> Option<(usize, usize)> {
    let start_pos = content.find(&markers.start)?;
    let search_from = start_pos + markers.start.len();
    let mut end_pos = content[search_from..].find(&markers.end)? + search_from + markers.end.len();
    
    // Include trailing newline if present (to match generate_with_markers format)
    if end_pos < content.len() && content.as_bytes()[end_pos] == b'\n' {
        end_pos += 1;
    }
    
    Some((start_pos, end_pos))
}

/// Checks if content contains TOC markers.
pub fn has_toc_markers(content: &str, markers: &TocMarkers) -> bool {
    find_toc_markers(content, markers).is_some()
}

/// Extracts the current TOC content between markers.
///
/// # Returns
/// The content between markers (including the markers themselves)
pub fn extract_toc_content(content: &str, markers: &TocMarkers) -> Option<String> {
    let (start, end) = find_toc_markers(content, markers)?;
    Some(content[start..end].to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_markers() {
        let markers = TocMarkers::default();
        assert_eq!(markers.start, "<!-- TOC -->");
        assert_eq!(markers.end, "<!-- /TOC -->");
    }

    #[test]
    fn test_custom_markers() {
        let markers = TocMarkers::new("[[TOC]]".to_string(), "[[/TOC]]".to_string());
        assert_eq!(markers.start, "[[TOC]]");
        assert_eq!(markers.end, "[[/TOC]]");
    }

    #[test]
    fn test_find_toc_markers() {
        let content = "# Title\n\n<!-- TOC -->\n- [Link](#link)\n<!-- /TOC -->\n\n## Section";
        let markers = TocMarkers::default();
        
        let result = find_toc_markers(content, &markers);
        assert!(result.is_some());
        
        let (start, end) = result.unwrap();
        // Now includes trailing newline after end marker
        assert_eq!(&content[start..end], "<!-- TOC -->\n- [Link](#link)\n<!-- /TOC -->\n");
    }

    #[test]
    fn test_find_toc_markers_not_found() {
        let content = "# Title\n\n## Section";
        let markers = TocMarkers::default();
        
        assert!(find_toc_markers(content, &markers).is_none());
    }

    #[test]
    fn test_has_toc_markers() {
        let content = "<!-- TOC -->\n<!-- /TOC -->";
        let markers = TocMarkers::default();
        
        assert!(has_toc_markers(content, &markers));
    }

    #[test]
    fn test_extract_toc_content() {
        let content = "# Title\n\n<!-- TOC -->\n- [Test](#test)\n<!-- /TOC -->\n\n## Section";
        let markers = TocMarkers::default();
        
        let toc = extract_toc_content(content, &markers);
        assert!(toc.is_some());
        // Now includes trailing newline
        assert_eq!(toc.unwrap(), "<!-- TOC -->\n- [Test](#test)\n<!-- /TOC -->\n");
    }
}
