//! `serde` for a calendar date as `YYYY-MM-DD` (ISO 8601). `time::Date` has no human-readable
//! form without a crate feature, so a DTO names this module: `#[serde(with = "iso_date")]`. A text
//! that is not a calendar date fails the deserialization, which the extractor answers with 400.

use serde::{Deserialize, Deserializer, Serializer, de::Error as _, ser::Error as _};
use time::{Date, format_description::well_known::Iso8601};

pub fn serialize<S: Serializer>(date: &Date, serializer: S) -> Result<S::Ok, S::Error> {
    let text = date.format(&Iso8601::DATE).map_err(S::Error::custom)?;
    serializer.serialize_str(&text)
}

pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Date, D::Error> {
    let text = String::deserialize(deserializer)?;
    // The ISO parser also takes the basic form "20270309"; the contract is `YYYY-MM-DD` only.
    let bytes = text.as_bytes();
    let dashes = (bytes.get(4), bytes.get(7)) == (Some(&b'-'), Some(&b'-'));
    if bytes.len() != 10 || !dashes {
        return Err(D::Error::custom("a date is YYYY-MM-DD"));
    }
    Date::parse(&text, &Iso8601::DATE).map_err(D::Error::custom)
}

/// The same `YYYY-MM-DD` form for an optional date: `null` is `None`. With `#[serde(default)]`
/// an absent field is `None` too.
pub mod option {
    use serde::{Deserialize, Deserializer, Serializer};
    use time::Date;

    pub fn serialize<S: Serializer>(date: &Option<Date>, serializer: S) -> Result<S::Ok, S::Error> {
        match date {
            Some(date) => super::serialize(date, serializer),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<Date>, D::Error> {
        #[derive(Deserialize)]
        struct Wrapped(#[serde(with = "super")] Date);
        Ok(Option::<Wrapped>::deserialize(deserializer)?.map(|Wrapped(date)| date))
    }
}

#[cfg(test)]
mod tests {
    use serde::{Deserialize, Serialize};
    use time::{Date, Month};

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Holder {
        #[serde(with = "super")]
        day: Date,
    }

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct MaybeHolder {
        #[serde(default, with = "super::option")]
        day: Option<Date>,
    }

    #[test]
    fn an_optional_date_round_trips_and_null_or_absent_is_none() {
        let some = MaybeHolder {
            day: Some(Date::from_calendar_date(2027, Month::March, 9).unwrap()),
        };
        let json = serde_json::to_string(&some).unwrap();
        assert_eq!(json, r#"{"day":"2027-03-09"}"#);
        assert_eq!(serde_json::from_str::<MaybeHolder>(&json).unwrap(), some);
        assert_eq!(
            serde_json::to_string(&MaybeHolder { day: None }).unwrap(),
            r#"{"day":null}"#
        );
        assert_eq!(
            serde_json::from_str::<MaybeHolder>(r#"{"day":null}"#)
                .unwrap()
                .day,
            None
        );
        assert_eq!(serde_json::from_str::<MaybeHolder>("{}").unwrap().day, None);
        assert!(serde_json::from_str::<MaybeHolder>(r#"{"day":"20270309"}"#).is_err());
    }

    #[test]
    fn a_date_round_trips_as_yyyy_mm_dd() {
        let holder = Holder {
            day: Date::from_calendar_date(2027, Month::March, 9).unwrap(),
        };

        let json = serde_json::to_string(&holder).unwrap();
        let back: Holder = serde_json::from_str(&json).unwrap();

        assert_eq!(json, r#"{"day":"2027-03-09"}"#);
        assert_eq!(back, holder);
    }

    #[test]
    fn a_text_that_is_not_a_calendar_date_is_refused() {
        for text in [
            "2027-02-30",
            "2027-13-01",
            "27-03-09",
            "2027-3-9",
            "20270309",
            "",
            "2027-W10-2",
            "2027-068",
        ] {
            let json = format!(r#"{{"day":"{text}"}}"#);

            assert!(serde_json::from_str::<Holder>(&json).is_err(), "{text}");
        }
        assert!(serde_json::from_str::<Holder>(r#"{"day":20270309}"#).is_err());
    }
}
