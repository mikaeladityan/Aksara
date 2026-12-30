//! The list search text (`q`) rules that every admin list shares (admin-accounts BR12a, S22,
//! D04): the validation of the text, its trim, and the `LIKE` escape of the pattern.

use validator::ValidationError;

/// BR12a: a search text holds a run of at least 3 letters or digits (Unicode) after the trim, so
/// `pg_trgm` builds a trigram from it and the index bounds the scan (S22). The length rule is a
/// separate `length` check on the field.
pub fn validate_search(value: &str) -> Result<(), ValidationError> {
    let mut run = 0;
    for c in value.trim().chars() {
        run = if c.is_alphanumeric() { run + 1 } else { 0 };
        if run >= 3 {
            return Ok(());
        }
    }
    Err(ValidationError::new("search_too_short")
        .with_message("needs 3 letters or digits in a row".into()))
}

/// A list `q` after the BR12a validation, trimmed; a blank text is no filter.
pub fn trimmed_search(q: Option<String>) -> Option<String> {
    q.map(|q| q.trim().to_owned()).filter(|q| !q.is_empty())
}

/// Escapes `\`, `%`, and `_` so a search text is matched literally (D04).
pub fn escape_like(text: &str) -> String {
    text.replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

#[cfg(test)]
mod tests {
    use super::{escape_like, trimmed_search, validate_search};

    /// The BR12a case table (admin-accounts plan N2). `isSearchable` in apps/admin tests the
    /// same cases; the DTO tests of each list check the length rule.
    const CASES: [(&str, bool); 10] = [
        ("ab", false),
        ("!!!", false),
        ("a.b", false),
        ("ñ.ñ", false),
        ("abc", true),
        ("%abc", true),
        ("a_bcd", true),
        ("Ñoño", true),
        ("ابت", true),
        ("  abc  ", true),
    ];

    #[test]
    fn search_text_follows_br12a() {
        for (q, ok) in CASES {
            assert_eq!(validate_search(q).is_ok(), ok, "{q:?}");
        }
    }

    #[test]
    fn a_blank_search_is_no_filter() {
        assert_eq!(
            trimmed_search(Some("  abc ".into())).as_deref(),
            Some("abc")
        );
        assert_eq!(trimmed_search(Some("   ".into())), None);
        assert_eq!(trimmed_search(None), None);
    }

    #[test]
    fn the_like_wildcards_are_escaped() {
        assert_eq!(escape_like(r"a%b_c\d"), r"a\%b\_c\\d");
    }
}
