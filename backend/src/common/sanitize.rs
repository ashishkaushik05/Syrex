/// Sanitize a string by trimming, removing control characters, and collapsing whitespace
pub fn sanitize_string(s: &str, max_len: usize) -> String {
    s.trim()
        .chars()
        .filter(|c| !c.is_control() || c.is_whitespace())
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .chars()
        .take(max_len)
        .collect()
}

/// Sanitize a name field (max 100 chars)
pub fn sanitize_name(name: &str) -> String {
    sanitize_string(name, 100)
}

/// Sanitize a description field (max 2000 chars)
pub fn sanitize_description(desc: &str) -> String {
    sanitize_string(desc, 2000)
}

/// Sanitize a note/comment field (max 500 chars)
pub fn sanitize_note(note: &str) -> String {
    sanitize_string(note, 500)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sanitize_string() {
        assert_eq!(sanitize_string("  hello  world  ", 100), "hello world");
        assert_eq!(sanitize_string("hello\nworld", 100), "hello world");
        assert_eq!(sanitize_string("hello\tworld", 100), "hello world");
        assert_eq!(sanitize_string("hello   world", 100), "hello world");
    }

    #[test]
    fn test_sanitize_string_max_len() {
        let long = "a".repeat(200);
        assert_eq!(sanitize_string(&long, 50).len(), 50);
    }

    #[test]
    fn test_sanitize_name() {
        assert_eq!(sanitize_name("  John Doe  "), "John Doe");
    }

    #[test]
    fn test_sanitize_description() {
        let desc = "  This is a\n\nmulti-line\tdescription  ";
        assert_eq!(
            sanitize_description(desc),
            "This is a multi-line description"
        );
    }
}
