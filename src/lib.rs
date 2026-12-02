//! Hijri (Islamic) calendar dates for [`jiff`]: conversion from and to
//! Gregorian dates, calendar math, `strftime`-style formatting, and Arabic and
//! English month names.
//!
//! This is the Rust port of [`php-hijri`](https://github.com/Pharaonic/php-hijri):
//! the same Gregorian date gives the same Hijri date in both libraries,
//! including the default adjustment of one day back.
//!
//! ```
//! use jiff::civil::date;
//! use pharaonic_hijri::{HijriDate, Language};
//!
//! let ramadan = HijriDate::from_gregorian(date(2024, 3, 11))?;
//!
//! assert_eq!(ramadan.to_string(), "1445-09-01");
//! assert_eq!(ramadan.strftime("%-d %B %Y", Language::Arabic)?, "1 رَمضان 1445");
//! assert_eq!(ramadan.checked_add_months(1)?.to_gregorian()?, date(2024, 4, 10));
//! # Ok::<(), pharaonic_hijri::Error>(())
//! ```
//!
//! A [`jiff::Timestamp`], such as a database `created_at`, is an instant with
//! no date of its own. Choose the time zone the date is read in first:
//!
//! ```
//! use jiff::{Timestamp, tz::TimeZone};
//! use pharaonic_hijri::HijriDate;
//!
//! let created_at: Timestamp = "2024-03-10T23:30:00Z".parse().unwrap();
//! let riyadh = TimeZone::get("Asia/Riyadh").unwrap();
//!
//! let hijri = HijriDate::from_gregorian(created_at.to_zoned_datetime(riyadh))?;
//!
//! assert_eq!(hijri.to_string(), "1445-09-01");
//! # Ok::<(), pharaonic_hijri::Error>(())
//! ```
//!
//! # Features
//!
//! - `serde`: serializes a [`HijriDate`] as its `YYYY-MM-DD` string. Off by
//!   default.

mod calendar;
mod converter;
mod date;
mod error;
mod language;
#[cfg(feature = "serde")]
mod serde;
mod strftime;

pub use converter::Converter;
pub use date::HijriDate;
pub use error::Error;
pub use language::Language;
