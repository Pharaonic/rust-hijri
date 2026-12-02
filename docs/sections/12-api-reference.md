## API Reference

Everything is imported from the crate root: `use pharaonic_hijri::{Converter, Error, HijriDate, Language};`. The full reference, with an example for every item, is on [docs.rs](https://docs.rs/pharaonic-hijri).

### HijriDate

| Method | Description | Returns |
| --- | --- | --- |
| `HijriDate::new(year: i16, month: i8, day: i8)` | A date from its parts | `Result<HijriDate, Error>` |
| `HijriDate::from_gregorian(date: impl Into<civil::Date>)` | Converts a Jiff `Date`, `DateTime` or `ZonedDateTime` with the default adjustment | `Result<HijriDate, Error>` |
| `to_gregorian(self)` | Converts back with the default adjustment | `Result<civil::Date, Error>` |
| `year(self)` | The year | `i16` |
| `month(self)` | The month, 1 to 12 | `i8` |
| `day(self)` | The day of the month | `i8` |
| `month_name(self, language: Language)` | The month's name | `&'static str` |
| `is_leap_year(self)` | Whether the year has 355 days | `bool` |
| `days_in_month(self)` | 29 or 30 | `i8` |
| `days_in_year(self)` | 354 or 355 | `i16` |
| `day_of_year(self)` | 1 to 355 | `i16` |
| `checked_add_days(self, days: i32)` | Adds days, negative to go back | `Result<HijriDate, Error>` |
| `checked_add_months(self, months: i32)` | Adds months, keeping the day or the month's last day | `Result<HijriDate, Error>` |
| `checked_add_years(self, years: i32)` | Adds years, like `checked_add_months` | `Result<HijriDate, Error>` |
| `days_until(self, other: HijriDate)` | Days to `other`, negative when earlier | `i32` |
| `months_until(self, other: HijriDate)` | Whole months to `other` | `i32` |
| `years_until(self, other: HijriDate)` | Whole years to `other` | `i32` |
| `strftime(self, format: &str, language: Language)` | Formats with the [strftime directives](#formatting) | `Result<String, Error>` |

| Constant / trait | Description |
| --- | --- |
| `HijriDate::MIN` / `HijriDate::MAX` | `0001-01-01` and `9999-12-29` |
| `Display` | `YYYY-MM-DD` |
| `FromStr` | Parses `YYYY-MM-DD` |
| `Copy`, `Eq`, `Ord`, `Hash`, `Debug` | Compare, sort and hash dates |
| `Serialize`, `Deserialize` | With the `serde` feature: the `YYYY-MM-DD` string |

### Converter

| Item | Description | Returns |
| --- | --- | --- |
| `Converter::new(adjustment: i32)` | A converter with an adjustment in days | `Converter` |
| `Converter::default()` | The default adjustment | `Converter` |
| `Converter::DEFAULT_ADJUSTMENT` | `-1` | `i32` |
| `adjustment(self)` | Its adjustment | `i32` |
| `to_hijri(self, date: impl Into<civil::Date>)` | Gregorian to Hijri | `Result<HijriDate, Error>` |
| `to_gregorian(self, date: HijriDate)` | Hijri to Gregorian | `Result<civil::Date, Error>` |

### Language

| Variant | Month names |
| --- | --- |
| `Language::Arabic` | `مُحرَّم` … `ذو الحِجّة` |
| `Language::English` | `Muharram` … `Dhu Al-Hijjah` |

`Language` implements `FromStr`: `"ar"`, `"en"`, `"arabic"` and `"english"` parse in any case, and other text returns `Error::UnknownLanguage`.

`Language` is `#[non_exhaustive]`: more languages may be added in a minor release.

### Error

| Variant | Description |
| --- | --- |
| `Error::InvalidDate` | The month or the day doesn't exist |
| `Error::OutOfRange` | Outside the supported range |
| `Error::Parse` | Not a `YYYY-MM-DD` string |
| `Error::UnknownDirective` | An unsupported `strftime` directive |
| `Error::UnknownLanguage` | Not a supported language code or name |

See [Errors](#errors) for when each one happens.
