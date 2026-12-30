//! Refuses a new password that an attacker tries first (BR32 of admin-auth, NIST SP 800-63B-4).
//!
//! The list is the part of SecLists `Pwdb_top-1000000` with 12 or more characters: lower case, no
//! repeats, sorted by bytes. Shorter entries fail the length rule anyway. It is part of the binary, so no
//! password and no hash leaves the server. License: `common_passwords.LICENSE.txt`.

use std::sync::LazyLock;

static LIST: LazyLock<Vec<&'static str>> =
    LazyLock::new(|| include_str!("common_passwords.txt").lines().collect());

/// The product name: the first guess after the common words.
const PRODUCT: &str = "aksara";
/// A shorter word would refuse many good passwords.
const MIN_WORD_LETTERS: usize = 3;

/// True for a listed password, and for one that has only the letters of a `personal` word or of the
/// product name, with any digits and symbols around them (`Aksara2026!!`). Letter case is ignored.
pub(super) fn is_common(password: &str, personal: &[&str]) -> bool {
    let lower = password.to_lowercase();
    if LIST.binary_search(&lower.as_str()).is_ok() {
        return true;
    }
    let typed = letters(&lower);
    let email_names = personal
        .iter()
        .filter_map(|word| word.split_once('@').map(|(name, _)| name));
    personal
        .iter()
        .copied()
        .chain(email_names)
        .chain([PRODUCT])
        .map(letters)
        .any(|word| word.chars().count() >= MIN_WORD_LETTERS && word == typed)
}

fn letters(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphabetic())
        .flat_map(char::to_lowercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{LIST, is_common};

    const PERSONAL: [&str; 2] = ["budi.santoso@example.com", "Budi Santoso"];

    #[test]
    fn the_list_is_sorted_lower_case_and_long_enough_to_matter() {
        assert!(LIST.len() > 25_000, "{}", LIST.len());
        assert!(LIST.is_sorted());
        for word in LIST.iter() {
            assert!((12..=128).contains(&word.chars().count()), "{word}");
            assert_eq!(*word, word.to_lowercase());
        }
    }

    #[test]
    fn listed_personal_and_product_passwords_are_common_in_any_case() {
        for password in [
            "password1234",
            "PassWord1234",
            "123456789012",
            "bismillah123",
            "Aksara2026!!",
            "BudiSantoso1990",
            "budi.santoso-99",
            "budi.santoso@example.com",
        ] {
            assert!(is_common(password, &PERSONAL), "{password}");
        }
    }

    #[test]
    fn other_passwords_pass_also_when_they_contain_a_personal_word() {
        for password in [
            "correct horse battery staple",
            "budi santoso minum kopi",
            "aksara di atas batu",
            "7f3K-99ab-2210-xx",
        ] {
            assert!(!is_common(password, &PERSONAL), "{password}");
        }
        // A name of one or two letters, or without letters, refuses nothing.
        assert!(!is_common("a-8472-9104-7291", &["A", "77@example.com", ""]));
        assert!(!is_common(
            "8472-9104-7291-5530",
            &["A", "77@example.com", ""]
        ));
    }
}
