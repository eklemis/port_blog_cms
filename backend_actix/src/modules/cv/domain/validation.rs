//! Length limits on a CV's text fields, checked before the write reaches
//! Postgres.
//!
//! Three columns on `resumes` are bounded `varchar` rather than `text` —
//! `role` and `display_name` at 100, `photo_url` at 500 — and the migration
//! `m20220101_000010_create_resume_table` is the source of truth for those
//! numbers. Everything else a CV carries is `text` or `jsonb` and has no
//! length to check, `bio` and `language` included.
//!
//! The checks live here, in the domain, rather than in the adapter, so that
//! over-long input is a validation error the caller can act on instead of a
//! constraint violation surfacing as a 500. That is the same reasoning the
//! blog module's slug rules carry.
//!
//! **Characters, not bytes.** Postgres measures `varchar(n)` in characters, so
//! these checks count `chars()`. Using `str::len()` would reject 100 accented
//! characters — which the column accepts — because each occupies two bytes.

use std::fmt;

/// Longest `role` the `resumes.role` column accepts.
pub const MAX_ROLE_CHARS: usize = 100;

/// Longest `display_name` the `resumes.display_name` column accepts.
pub const MAX_DISPLAY_NAME_CHARS: usize = 100;

/// Longest `photo_url` the `resumes.photo_url` column accepts.
pub const MAX_PHOTO_URL_CHARS: usize = 500;

/// A text field longer than its column allows.
///
/// Carries the field and both lengths rather than a formatted string so the
/// adapter decides the wording and the error code, and a test can assert on
/// which field was rejected without matching on prose.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FieldTooLong {
    /// The offending field, named as it appears in the request body.
    pub field: &'static str,
    /// The most characters that field accepts.
    pub max: usize,
    /// How many characters were supplied.
    pub actual: usize,
}

impl fmt::Display for FieldTooLong {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} must be at most {} characters, got {}",
            self.field, self.max, self.actual
        )
    }
}

impl std::error::Error for FieldTooLong {}

/// Checks one field against its limit.
///
/// `field` is the name the caller used in the request body, so the message
/// points at something the client can find.
pub fn check_length(field: &'static str, value: &str, max: usize) -> Result<(), FieldTooLong> {
    let actual = value.chars().count();
    if actual > max {
        return Err(FieldTooLong { field, max, actual });
    }
    Ok(())
}

/// Checks every length-bounded field a CV write carries.
///
/// Returns the first violation rather than collecting them: the three fields
/// are independent, and a client that fixes one and resubmits learns about the
/// next. Reporting them together would mean a shape the rest of the API's
/// errors do not have.
pub fn check_cv_lengths(
    role: &str,
    display_name: &str,
    photo_url: &str,
) -> Result<(), FieldTooLong> {
    check_length("role", role, MAX_ROLE_CHARS)?;
    check_length("display_name", display_name, MAX_DISPLAY_NAME_CHARS)?;
    check_length("photo_url", photo_url, MAX_PHOTO_URL_CHARS)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The limit is the column's, so a value of exactly that length has to be
    /// accepted — an off-by-one here would refuse input the database stores
    /// perfectly well.
    #[test]
    fn a_field_of_exactly_the_limit_is_accepted() {
        assert_eq!(check_length("role", &"a".repeat(100), 100), Ok(()));
    }

    #[test]
    fn one_character_past_the_limit_is_rejected() {
        let err = check_length("role", &"a".repeat(101), 100).expect_err("should be rejected");
        assert_eq!(
            err,
            FieldTooLong {
                field: "role",
                max: 100,
                actual: 101,
            }
        );
    }

    /// `varchar(100)` holds 100 *characters*. Counting bytes would reject a
    /// name written in any script whose characters are multi-byte, which is
    /// most of them — and this project's own console is used in Indonesian.
    #[test]
    fn multi_byte_characters_count_as_one_each() {
        // 100 characters, 200 bytes.
        let accented = "é".repeat(100);
        assert_eq!(accented.chars().count(), 100);
        assert_eq!(accented.len(), 200);
        assert_eq!(check_length("display_name", &accented, 100), Ok(()));

        // Three bytes per character, and still only 100 of them.
        let japanese = "本".repeat(100);
        assert_eq!(japanese.len(), 300);
        assert_eq!(check_length("display_name", &japanese, 100), Ok(()));
    }

    /// Emoji outside the BMP are a single character to Postgres as well, so a
    /// display name full of them is storable.
    #[test]
    fn astral_characters_count_as_one_each() {
        let emoji = "🙂".repeat(100);
        assert_eq!(emoji.chars().count(), 100);
        assert_eq!(check_length("display_name", &emoji, 100), Ok(()));
        assert!(check_length("display_name", &"🙂".repeat(101), 100).is_err());
    }

    #[test]
    fn an_empty_field_is_within_every_limit() {
        assert_eq!(check_cv_lengths("", "", ""), Ok(()));
    }

    /// Each field is checked against its own column's limit, not a shared one.
    /// A 300-character `photo_url` is fine where a 300-character `role` is not.
    #[test]
    fn each_field_carries_its_own_limit() {
        let three_hundred = "a".repeat(300);

        assert_eq!(check_cv_lengths("Engineer", "Jane", &three_hundred), Ok(()));

        let err = check_cv_lengths(&three_hundred, "Jane", "").expect_err("role is over 100");
        assert_eq!(err.field, "role");
        assert_eq!(err.max, MAX_ROLE_CHARS);
    }

    #[test]
    fn photo_url_is_rejected_past_five_hundred() {
        let err =
            check_cv_lengths("Engineer", "Jane", &"a".repeat(501)).expect_err("should be rejected");
        assert_eq!(err.field, "photo_url");
        assert_eq!(err.max, MAX_PHOTO_URL_CHARS);
        assert_eq!(err.actual, 501);
    }

    /// `role` is checked before `display_name`, which is checked before
    /// `photo_url`. The order is arbitrary but fixed, so the message a client
    /// sees for a body with several faults does not move around between
    /// releases.
    #[test]
    fn the_first_violation_in_field_order_is_reported() {
        let long = "a".repeat(600);
        let err = check_cv_lengths(&long, &long, &long).expect_err("all three are over");
        assert_eq!(err.field, "role");
    }

    #[test]
    fn the_message_names_the_field_and_both_lengths() {
        let err = check_length("role", &"a".repeat(150), 100).unwrap_err();
        assert_eq!(
            err.to_string(),
            "role must be at most 100 characters, got 150"
        );
    }
}
