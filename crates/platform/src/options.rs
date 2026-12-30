//! The answer of an options endpoint: a choice that a form of another module needs (S27, ADR 0017).

use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};
use uuid::Uuid;
use validator::{Validate, ValidationError};

use crate::search::{trimmed_search, validate_search};

/// Rows of one answer. More matches means: type more.
pub const MAX_OPTIONS: i64 = 20;
const MAX_IDS: usize = 20;

/// Query of every options endpoint: nothing (the first rows), `q`, or `ids`.
#[derive(Debug, Default, Deserialize, Validate, IntoParams)]
#[into_params(parameter_in = Query)]
#[serde(deny_unknown_fields)]
#[validate(schema(function = "one_of_both"))]
pub struct OptionQuery {
    /// 3 to 100 characters with a run of 3 letters or digits.
    #[validate(length(min = 3, max = 100), custom(function = "validate_search"))]
    pub q: Option<String>,
    /// At most 20 ids, separated by commas: the labels of choices that a URL holds. Not together with `q`.
    #[validate(custom(function = "validate_ids"))]
    pub ids: Option<String>,
}

/// What the caller asks for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OptionFilter {
    First,
    Search(String),
    Ids(Vec<Uuid>),
}

impl From<OptionQuery> for OptionFilter {
    fn from(query: OptionQuery) -> Self {
        if let Some(ids) = query.ids {
            return Self::Ids(parse_ids(&ids).unwrap_or_default());
        }
        trimmed_search(query.q).map_or(Self::First, Self::Search)
    }
}

fn parse_ids(text: &str) -> Option<Vec<Uuid>> {
    text.split(',').map(|id| id.trim().parse().ok()).collect()
}

fn validate_ids(text: &str) -> Result<(), ValidationError> {
    match parse_ids(text) {
        Some(ids) if ids.len() <= MAX_IDS => Ok(()),
        _ => Err(ValidationError::new("ids")),
    }
}

fn one_of_both(query: &OptionQuery) -> Result<(), ValidationError> {
    if query.q.is_some() && query.ids.is_some() {
        return Err(ValidationError::new("q_or_ids"));
    }
    Ok(())
}

/// One choice. It never holds a count, a status, or contact data.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, ToSchema, sqlx::FromRow)]
pub struct OptionDto {
    pub id: Uuid,
    pub label: String,
    /// Tells two equal labels apart.
    pub hint: Option<String>,
}

/// At most 20 choices, sorted by label. There is no next page.
#[derive(Debug, Serialize, ToSchema)]
pub struct OptionList {
    pub items: Vec<OptionDto>,
}

#[cfg(test)]
mod tests {
    use uuid::Uuid;
    use validator::Validate;

    use super::{OptionFilter, OptionQuery};

    fn query(q: Option<&str>, ids: Option<&str>) -> OptionQuery {
        OptionQuery {
            q: q.map(str::to_owned),
            ids: ids.map(str::to_owned),
        }
    }

    #[test]
    fn a_query_is_empty_a_search_or_a_list_of_ids() {
        let (a, b) = (Uuid::now_v7(), Uuid::now_v7());
        let both = format!("{a}, {b}");

        for (query, filter) in [
            (query(None, None), OptionFilter::First),
            (
                query(Some(" staf "), None),
                OptionFilter::Search("staf".to_owned()),
            ),
            (query(None, Some(&both)), OptionFilter::Ids(vec![a, b])),
        ] {
            assert!(query.validate().is_ok(), "{query:?}");
            assert_eq!(OptionFilter::from(query), filter);
        }
    }

    #[test]
    fn both_fields_too_many_ids_and_bad_text_are_refused() {
        let id = Uuid::now_v7().to_string();
        let many = vec![id.as_str(); 21].join(",");
        for bad in [
            query(Some("staf"), Some(&id)),
            query(Some("ab"), None),
            query(Some("!!!"), None),
            query(None, Some("")),
            query(None, Some("x")),
            query(None, Some(&many)),
        ] {
            assert!(bad.validate().is_err(), "{bad:?}");
        }
        assert!(
            query(None, Some(&vec![id.as_str(); 20].join(",")))
                .validate()
                .is_ok()
        );
    }
}
