#![forbid(unsafe_code)]

/// Returns the input with one leading Unicode byte order mark removed.
/// The result borrows from the original string.
pub fn strip_bom(input: &str) -> &str {
    input.strip_prefix('\u{feff}').unwrap_or(input)
}

#[cfg(test)]
mod tests {
    use super::strip_bom;

    #[test]
    fn matches_upstream_string_behavior() {
        let cases = [
            ("", ""),
            ("hello", "hello"),
            ("\u{feff}", ""),
            ("\u{feff}hello", "hello"),
            ("\u{feff}\u{feff}hello", "\u{feff}hello"),
            ("hello\u{feff}", "hello\u{feff}"),
            (" \u{feff}hello", " \u{feff}hello"),
            ("\u{feff}\u{1f680}", "\u{1f680}"),
        ];

        for (input, expected) in cases {
            assert_eq!(strip_bom(input), expected, "{input:?}");
        }
    }
}
