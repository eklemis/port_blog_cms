//! How long a CV's short text fields may be.
//!
//! The limits are the column widths in
//! `m20220101_000010_create_resume_table`. They are checked here because
//! Postgres reports an overlong value as a failed write, which is
//! indistinguishable from a real fault by the time it reaches a handler.
//!
//! There is no minimum. The console creates a CV with every field empty and
//! fills it in afterwards, so an empty `role` has to stay acceptable.

use std::fmt;

/// Longest `role`, in characters.
pub const MAX_ROLE_CHARS: usize = 100;
/// Longest `display_name`, in characters.
pub const MAX_DISPLAY_NAME_CHARS: usize = 100;
/// Longest `photo_url`, in characters.
pub const MAX_PHOTO_URL_CHARS: usize = 500;

/// Which short text field was too long.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CVTextTooLong {
    /// `role` exceeds [`MAX_ROLE_CHARS`].
    Role,
    /// `display_name` exceeds [`MAX_DISPLAY_NAME_CHARS`].
    DisplayName,
    /// `photo_url` exceeds [`MAX_PHOTO_URL_CHARS`].
    PhotoUrl,
}

impl fmt::Display for CVTextTooLong {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (field, max) = match self {
            Self::Role => ("Role", MAX_ROLE_CHARS),
            Self::DisplayName => ("Display name", MAX_DISPLAY_NAME_CHARS),
            Self::PhotoUrl => ("Photo URL", MAX_PHOTO_URL_CHARS),
        };
        write!(f, "{field} must be at most {max} characters")
    }
}

/// Reports the first field that would not fit its column.
///
/// Counts characters rather than bytes, as `VARCHAR(n)` does.
pub fn check_text_limits(
    role: &str,
    display_name: &str,
    photo_url: &str,
) -> Result<(), CVTextTooLong> {
    if role.chars().count() > MAX_ROLE_CHARS {
        return Err(CVTextTooLong::Role);
    }
    if display_name.chars().count() > MAX_DISPLAY_NAME_CHARS {
        return Err(CVTextTooLong::DisplayName);
    }
    if photo_url.chars().count() > MAX_PHOTO_URL_CHARS {
        return Err(CVTextTooLong::PhotoUrl);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_fields_are_accepted() {
        assert_eq!(check_text_limits("", "", ""), Ok(()));
    }

    /// Multi-byte on purpose: counting bytes would refuse a 100-character
    /// name the column has room for.
    #[test]
    fn a_field_exactly_at_its_limit_is_accepted() {
        assert_eq!(
            check_text_limits(&"é".repeat(100), &"語".repeat(100), &"é".repeat(500)),
            Ok(())
        );
    }

    #[test]
    fn one_character_over_names_the_field() {
        assert_eq!(
            check_text_limits(&"x".repeat(101), "", ""),
            Err(CVTextTooLong::Role)
        );
        assert_eq!(
            check_text_limits("", &"x".repeat(101), ""),
            Err(CVTextTooLong::DisplayName)
        );
        assert_eq!(
            check_text_limits("", "", &"x".repeat(501)),
            Err(CVTextTooLong::PhotoUrl)
        );
    }
}
