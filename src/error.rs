use std::fmt;

/// The error returned when a Hijri date cannot be built, converted, parsed or
/// formatted.
///
/// # Example
///
/// ```
/// use pharaonic_hijri::{Error, HijriDate};
///
/// assert_eq!(HijriDate::new(1445, 2, 30), Err(Error::InvalidDate));
/// assert_eq!(Error::InvalidDate.to_string(), "invalid hijri date");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Error {
    /// The month or the day does not exist in the Hijri calendar, such as
    /// 1445-02-30 (Safar 1445 has 29 days).
    InvalidDate,
    /// The date is outside the supported range: Hijri years 1 to 9999, and
    /// the Gregorian dates that `jiff` supports.
    OutOfRange,
    /// The text is not a Hijri date in the `YYYY-MM-DD` format.
    Parse,
    /// The format string has a directive that
    /// [`HijriDate::strftime`](crate::HijriDate::strftime) does not support.
    UnknownDirective,
    /// The text is not a supported language: `ar`, `en`, `arabic` or
    /// `english`, in any case.
    UnknownLanguage,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::InvalidDate => "invalid hijri date",
            Self::OutOfRange => "date is outside the supported range",
            Self::Parse => "hijri date must use the YYYY-MM-DD format",
            Self::UnknownDirective => "unsupported strftime directive",
            Self::UnknownLanguage => "unknown language, expected ar or en",
        })
    }
}

impl std::error::Error for Error {}
