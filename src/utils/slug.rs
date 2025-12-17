use deunicode::deunicode;
use regex::Regex;
use unicode_normalization::UnicodeNormalization;
use unicode_segmentation::UnicodeSegmentation;
use lazy_static::lazy_static;

lazy_static! {
    /// Regex for matching markdown links: [text](url)
    static ref LINK_RE: Regex = Regex::new(r"\[([^\]]+)\]\([^\)]+\)").unwrap();
}

/// Removes markdown formatting from text.
///
/// This function removes:
/// - Inline code backticks
/// - Links (keeping only the text part)
/// - Bold and italic markers (**, __, *, _)
///
/// # Arguments
/// * `text` - The text to clean
///
/// # Returns
/// The cleaned text without markdown formatting
///
/// # Examples
/// ```
/// use mdtoc_gen::utils::slug::remove_markdown_formatting;
///
/// assert_eq!(remove_markdown_formatting("`code`"), "code");
/// assert_eq!(remove_markdown_formatting("[link](url)"), "link");
/// assert_eq!(remove_markdown_formatting("**bold**"), "bold");
/// ```
pub fn remove_markdown_formatting(text: &str) -> String {
    let mut result = text.to_string();

    // Remove inline code
    result = result.replace('`', "");

    // Remove links: [text](url) -> text
    result = LINK_RE.replace_all(&result, "$1").to_string();

    // Remove bold/italic
    result = result.replace("**", "");
    result = result.replace("__", "");
    result = result.replace('*', "");
    result = result.replace('_', "");

    result
}

/// Generates a GitHub-compatible slug from header text.
///
/// The slug generation process:
/// 1. Removes markdown formatting
/// 2. Normalizes Unicode (NFD form)
/// 3. Converts to ASCII where possible
/// 4. Converts to lowercase
/// 5. Replaces spaces and special characters with hyphens
/// 6. Removes consecutive hyphens
/// 7. Trims hyphens from start and end
///
/// # Arguments
/// * `text` - The header text to convert to a slug
///
/// # Returns
/// A GitHub-compatible URL slug
///
/// # Examples
/// ```
/// use mdtoc_gen::utils::slug::generate_slug;
///
/// assert_eq!(generate_slug("Hello World"), "hello-world");
/// assert_eq!(generate_slug("C++ Programming"), "c-programming");
/// assert_eq!(generate_slug("`code` block"), "code-block");
/// ```
pub fn generate_slug(text: &str) -> String {
    // Remove markdown formatting
    let clean = remove_markdown_formatting(text);

    // Normalize Unicode (NFD form)
    let normalized: String = clean.nfkd().collect();

    // Convert to ASCII where possible
    let ascii = deunicode(&normalized);

    // Convert to lowercase
    let lower = ascii.to_lowercase();

    // Replace spaces and special chars with hyphens
    let slug = lower
        .graphemes(true)
        .map(|g| {
            if g.chars().all(|c| c.is_alphanumeric()) {
                g
            } else if g == " " || g == "-" {
                "-"
            } else {
                ""
            }
        })
        .collect::<String>();

    // Remove consecutive hyphens
    let mut result = String::new();
    let mut prev_hyphen = false;

    for ch in slug.chars() {
        if ch == '-' {
            if !prev_hyphen {
                result.push(ch);
            }
            prev_hyphen = true;
        } else {
            result.push(ch);
            prev_hyphen = false;
        }
    }

    // Trim hyphens from start and end
    result.trim_matches('-').to_string()
}

/// Generates a GitLab-compatible slug from header text.
///
/// GitLab slugs are similar to GitHub slugs but may have different
/// handling for certain characters. Currently uses the same logic as GitHub.
///
/// # Arguments
/// * `text` - The header text to convert to a slug
///
/// # Returns
/// A GitLab-compatible URL slug
pub fn generate_gitlab_slug(text: &str) -> String {
    // For now, GitLab and GitHub use the same slug generation
    generate_slug(text)
}

/// Handles duplicate slugs by appending a counter.
///
/// When multiple headers have the same text, this function ensures
/// each gets a unique slug by appending -1, -2, etc.
///
/// # Arguments
/// * `headers_with_slugs` - A mutable vector of (text, slug) tuples
///
/// # Examples
/// ```
/// use mdtoc_gen::utils::slug::handle_duplicate_slugs;
///
/// let mut headers = vec![
///     ("Intro".to_string(), "intro".to_string()),
///     ("Intro".to_string(), "intro".to_string()),
///     ("Intro".to_string(), "intro".to_string()),
/// ];
///
/// handle_duplicate_slugs(&mut headers);
///
/// assert_eq!(headers[0].1, "intro");
/// assert_eq!(headers[1].1, "intro-1");
/// assert_eq!(headers[2].1, "intro-2");
/// ```
pub fn handle_duplicate_slugs(headers_with_slugs: &mut [(String, String)]) {
    use std::collections::HashMap;

    let mut slug_counts: HashMap<String, usize> = HashMap::new();

    for (_text, slug) in headers_with_slugs.iter_mut() {
        let original_slug = slug.clone();
        let count = slug_counts.entry(original_slug.clone()).or_insert(0);

        if *count > 0 {
            *slug = format!("{}-{}", original_slug, count);
        }

        *count += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_remove_markdown_formatting() {
        assert_eq!(remove_markdown_formatting("plain text"), "plain text");
        assert_eq!(remove_markdown_formatting("`code`"), "code");
        assert_eq!(remove_markdown_formatting("**bold**"), "bold");
        assert_eq!(remove_markdown_formatting("__bold__"), "bold");
        assert_eq!(remove_markdown_formatting("*italic*"), "italic");
        assert_eq!(remove_markdown_formatting("_italic_"), "italic");
        assert_eq!(remove_markdown_formatting("[link](url)"), "link");
        assert_eq!(
            remove_markdown_formatting("**bold** and `code`"),
            "bold and code"
        );
    }

    #[test]
    fn test_generate_slug_basic() {
        assert_eq!(generate_slug("Hello World"), "hello-world");
        assert_eq!(generate_slug("Hello  World"), "hello-world");
        assert_eq!(generate_slug("Hello-World"), "hello-world");
        assert_eq!(generate_slug("Hello, World!"), "hello-world");
    }

    #[test]
    fn test_generate_slug_markdown() {
        assert_eq!(generate_slug("`code` block"), "code-block");
        assert_eq!(generate_slug("[link](url)"), "link");
        assert_eq!(generate_slug("**Bold** Text"), "bold-text");
        assert_eq!(generate_slug("*Italic* Text"), "italic-text");
    }

    #[test]
    fn test_generate_slug_unicode() {
        assert_eq!(generate_slug("Über das Leben"), "uber-das-leben");
        assert_eq!(generate_slug("Café"), "cafe");
        assert_eq!(generate_slug("日本語"), "ri-ben-yu");
        assert_eq!(generate_slug("Привет"), "privet");
    }

    #[test]
    fn test_generate_slug_special_chars() {
        assert_eq!(generate_slug("C++ Programming"), "c-programming");
        assert_eq!(generate_slug("C# Guide"), "c-guide");
        assert_eq!(generate_slug("Hello & World"), "hello-world");
        assert_eq!(generate_slug("Question?"), "question");
        assert_eq!(generate_slug("End!"), "end");
    }

    #[test]
    fn test_generate_slug_edge_cases() {
        assert_eq!(generate_slug(""), "");
        assert_eq!(generate_slug("   "), "");
        assert_eq!(generate_slug("---"), "");
        assert_eq!(generate_slug("!!!"), "");
        assert_eq!(generate_slug("-Hello-"), "hello");
        assert_eq!(generate_slug(" Hello World "), "hello-world");
    }

    #[test]
    fn test_generate_slug_numbers() {
        assert_eq!(generate_slug("Chapter 1"), "chapter-1");
        assert_eq!(generate_slug("1. Introduction"), "1-introduction");
        assert_eq!(generate_slug("Version 2.0"), "version-20");
    }

    #[test]
    fn test_generate_gitlab_slug() {
        // Currently same as GitHub
        assert_eq!(generate_gitlab_slug("Hello World"), "hello-world");
        assert_eq!(generate_gitlab_slug("C++"), "c");
    }

    #[test]
    fn test_handle_duplicate_slugs() {
        let mut headers = vec![
            ("Intro".to_string(), "intro".to_string()),
            ("Intro".to_string(), "intro".to_string()),
            ("Intro".to_string(), "intro".to_string()),
        ];

        handle_duplicate_slugs(&mut headers);

        assert_eq!(headers[0].1, "intro");
        assert_eq!(headers[1].1, "intro-1");
        assert_eq!(headers[2].1, "intro-2");
    }

    #[test]
    fn test_handle_duplicate_slugs_mixed() {
        let mut headers = vec![
            ("First".to_string(), "first".to_string()),
            ("Second".to_string(), "second".to_string()),
            ("First".to_string(), "first".to_string()),
            ("Third".to_string(), "third".to_string()),
            ("First".to_string(), "first".to_string()),
        ];

        handle_duplicate_slugs(&mut headers);

        assert_eq!(headers[0].1, "first");
        assert_eq!(headers[1].1, "second");
        assert_eq!(headers[2].1, "first-1");
        assert_eq!(headers[3].1, "third");
        assert_eq!(headers[4].1, "first-2");
    }

    #[test]
    fn test_handle_duplicate_slugs_no_duplicates() {
        let mut headers = vec![
            ("First".to_string(), "first".to_string()),
            ("Second".to_string(), "second".to_string()),
            ("Third".to_string(), "third".to_string()),
        ];

        let original = headers.clone();
        handle_duplicate_slugs(&mut headers);

        assert_eq!(headers, original);
    }
}
