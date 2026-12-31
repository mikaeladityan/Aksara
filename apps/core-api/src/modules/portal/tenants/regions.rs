//! The regencies and cities of Indonesia, from the official annex (see the header of `regions.txt`).
//! The list is small: each call reads it again, so no global is needed (A06).

use platform::search::trimmed_search;

const LIST: &str = include_str!("regions.txt");

/// One regency or city.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Region {
    pub code: &'static str,
    pub name: &'static str,
}

fn lines() -> impl Iterator<Item = (&'static str, &'static str)> {
    LIST.lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|line| line.split_once('|'))
}

/// A regency code has the form `11.01`; a province line has a two-digit code.
fn regions() -> impl Iterator<Item = Region> {
    lines()
        .filter(|(code, _)| code.len() == 5)
        .map(|(code, name)| Region { code, name })
}

pub(super) fn name_of(code: &str) -> Option<&'static str> {
    regions()
        .find(|region| region.code == code)
        .map(|region| region.name)
}

fn province_of(code: &str) -> Option<&'static str> {
    let prefix = code.get(..2)?;
    lines()
        .find(|(province, _)| *province == prefix)
        .and_then(|(_, rest)| rest.split('|').next())
}

/// At most `limit` regions whose name holds the search text, sorted by name, each with its province.
/// No text gives the first ones.
pub(super) fn search(q: Option<String>, limit: usize) -> Vec<(Region, &'static str)> {
    let needle = trimmed_search(q).unwrap_or_default().to_lowercase();
    let mut found: Vec<Region> = regions()
        .filter(|region| region.name.to_lowercase().contains(&needle))
        .collect();
    found.sort_by_key(|region| (region.name, region.code));
    found
        .into_iter()
        .take(limit)
        .map(|region| (region, province_of(region.code).unwrap_or_default()))
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::{lines, name_of, regions, search};

    #[test]
    fn each_province_holds_the_count_of_the_annex_recap() {
        // N5: 38 provinces, 416 Kabupaten, 98 Kota.
        let provinces: Vec<(&str, Vec<&str>)> = lines()
            .filter(|(code, _)| code.len() == 2)
            .map(|(code, rest)| (code, rest.split('|').collect()))
            .collect();
        assert_eq!(provinces.len(), 38);

        let mut totals = (0, 0);
        for (province, fields) in provinces {
            let count = |prefix: &str| {
                regions()
                    .filter(|r| r.code.starts_with(province) && r.name.starts_with(prefix))
                    .count()
            };
            let (kabupaten, kota) = (count("Kabupaten "), count("Kota "));
            assert_eq!(kabupaten.to_string(), fields[1], "Kabupaten of {province}");
            assert_eq!(kota.to_string(), fields[2], "Kota of {province}");
            totals = (totals.0 + kabupaten, totals.1 + kota);
        }

        assert_eq!(totals, (416, 98));
        assert_eq!(regions().count(), 514);
    }

    #[test]
    fn each_code_is_unique_and_well_formed() {
        let codes: HashSet<&str> = regions().map(|r| r.code).collect();

        assert_eq!(codes.len(), 514);
        assert!(codes.iter().all(|c| c.as_bytes()[2] == b'.'));
    }

    #[test]
    fn a_search_finds_by_part_of_the_name_without_case() {
        let found = search(Some("  SURABAYA ".to_owned()), 20);

        assert_eq!(found.len(), 1);
        assert_eq!(found[0].0.code, "35.78");
        assert_eq!(found[0].1, "Jawa Timur");
        assert_eq!(name_of("35.78"), Some("Kota Surabaya"));
        assert_eq!(name_of("99.99"), None);
        assert_eq!(search(None, 20).len(), 20);
        assert!(search(Some("zzzz".to_owned()), 20).is_empty());
    }
}
