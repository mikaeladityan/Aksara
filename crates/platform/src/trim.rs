//! Serde helper for text fields that are checked after a trim.

use serde::{Deserialize, Deserializer};

/// Reads the text and trims it, so the length check counts the trimmed value.
pub fn trimmed<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    String::deserialize(deserializer).map(|text| text.trim().to_owned())
}
