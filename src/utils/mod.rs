pub mod slug;

pub use slug::{generate_slug, generate_gitlab_slug, handle_duplicate_slugs, remove_markdown_formatting};

/// Strips YAML frontmatter from markdown content.
///
/// If content starts with `---`, searches for closing `---` and returns
/// content after it. Otherwise returns the original content.
///
/// # Arguments
/// * `content` - The markdown content potentially containing frontmatter
///
/// # Returns
/// Content without frontmatter
///
/// # Examples
/// ```
/// use mdtoc_gen::utils::strip_frontmatter;
///
/// let markdown = "---\ntitle: Test\n---\n\n# Header\n";
/// let stripped = strip_frontmatter(markdown);
/// assert_eq!(stripped, "\n# Header\n");
/// ```
pub fn strip_frontmatter(content: &str) -> &str {
    if content.starts_with("---") {
        if let Some(end_pos) = content[3..].find("\n---\n") {
            // Return content after the closing "---\n"
            return &content[end_pos + 3 + 5..];
        }
    }
    content
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strip_frontmatter_with_yaml() {
        let content = "---\ntitle: Test\nauthor: Me\n---\n\n# Header\n";
        let stripped = strip_frontmatter(content);
        assert_eq!(stripped, "\n# Header\n");
    }

    #[test]
    fn test_strip_frontmatter_without_yaml() {
        let content = "# Header\n## Subheader\n";
        let stripped = strip_frontmatter(content);
        assert_eq!(stripped, content);
    }

    #[test]
    fn test_strip_frontmatter_incomplete() {
        let content = "---\ntitle: Test\n# Header\n";
        let stripped = strip_frontmatter(content);
        assert_eq!(stripped, content);
    }

    #[test]
    fn test_strip_frontmatter_empty() {
        let content = "";
        let stripped = strip_frontmatter(content);
        assert_eq!(stripped, "");
    }
}
