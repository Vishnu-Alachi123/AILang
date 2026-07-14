//! Utility functions for the compiler

/// Escape a string for display
pub fn escape_string(s: &str) -> String {
    s.chars()
        .flat_map(|c| match c {
            '\n' => vec!['\\', 'n'],
            '\t' => vec!['\\', 't'],
            '\r' => vec!['\\', 'r'],
            '\\' => vec!['\\', '\\'],
            '"' => vec!['\\', '"'],
            c if c.is_control() => format!("\\u{:04x}", c as u32).chars().collect(),
            c => vec![c],
        })
        .collect()
}

/// Unescape a string literal
pub fn unescape_string(s: &str) -> Result<String, String> {
    let mut result = String::new();
    let mut chars = s.chars().peekable();
    
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => result.push('\n'),
                Some('t') => result.push('\t'),
                Some('r') => result.push('\r'),
                Some('0') => result.push('\0'),
                Some('\\') => result.push('\\'),
                Some('"') => result.push('"'),
                Some('\'') => result.push('\''),
                Some('u') => {
                    // Unicode escape: \uXXXX
                    let hex: String = chars.by_ref().take(4).collect();
                    if hex.len() != 4 {
                        return Err(format!("Invalid unicode escape: \\u{}", hex));
                    }
                    match u32::from_str_radix(&hex, 16) {
                        Ok(code) => match char::from_u32(code) {
                            Some(ch) => result.push(ch),
                            None => return Err(format!("Invalid unicode code point: {}", code)),
                        },
                        Err(_) => return Err(format!("Invalid hex in unicode escape: {}", hex)),
                    }
                }
                Some(c) => return Err(format!("Invalid escape sequence: \\{}", c)),
                None => return Err("Unexpected end of string after backslash".to_string()),
            }
        } else {
            result.push(c);
        }
    }
    
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_escape_string() {
        assert_eq!(escape_string("hello"), "hello");
        assert_eq!(escape_string("hello\nworld"), "hello\\nworld");
        assert_eq!(escape_string("tab\there"), "tab\\there");
        assert_eq!(escape_string("quote\"here"), "quote\\\"here");
    }
    
    #[test]
    fn test_unescape_string() {
        assert_eq!(unescape_string("hello").unwrap(), "hello");
        assert_eq!(unescape_string("hello\\nworld").unwrap(), "hello\nworld");
        assert_eq!(unescape_string("tab\\there").unwrap(), "tab\there");
        assert_eq!(unescape_string("quote\\\"here").unwrap(), "quote\"here");
        assert_eq!(unescape_string("\\u0041").unwrap(), "A");
    }
    
    #[test]
    fn test_unescape_invalid() {
        assert!(unescape_string("\\x").is_err());
        assert!(unescape_string("\\u123").is_err());
        assert!(unescape_string("\\").is_err());
    }
}
