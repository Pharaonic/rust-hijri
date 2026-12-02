use std::fmt;
use std::str::FromStr;

use jiff::civil;

use crate::{Converter, Error, Language, calendar, strftime};

/// A date in the Hijri (Islamic) calendar.
///
/// The calendar is tabular: odd months have 30 days, even months 29, and the
/// twelfth month has 30 days in the leap years 2, 5, 7, 10, 13, 15, 18, 21,
/// 24, 26 and 29 of each 30-year cycle. It is the same calendar as
/// `php-hijri`, which gives the same result for the same Gregorian date.
///
/// Dates are ordered and compared in the Hijri calendar, and printed as
/// `YYYY-MM-DD`. The supported range is from [`HijriDate::MIN`] (1-01-01) to
/// [`HijriDate::MAX`] (9999-12-29).
///
/// # Example
///
/// ```
/// use jiff::civil::date;
/// use pharaonic_hijri::{HijriDate, Language};
///
/// let hijri = HijriDate::from_gregorian(date(2024, 3, 21))?;
///
/// assert_eq!(hijri.to_string(), "1445-09-11");
/// assert_eq!(hijri.month_name(Language::English), "Ramadan");
/// assert_eq!(hijri.to_gregorian()?, date(2024, 3, 21));
/// # Ok::<(), pharaonic_hijri::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct HijriDate {
    year: i16,
    month: i8,
    day: i8,
}

impl HijriDate {
    /// The first supported date: 1 Muharram 1 AH.
    pub const MIN: Self = Self {
        year: 1,
        month: 1,
        day: 1,
    };

    /// The last supported date: 29 Dhu Al-Hijjah 9999 AH.
    pub const MAX: Self = Self {
        year: 9999,
        month: 12,
        day: 29,
    };

    /// Creates a Hijri date from its year, month (1 to 12) and day.
    ///
    /// # Errors
    ///
    /// Returns [`Error::OutOfRange`] when the year is outside 1 to 9999, and
    /// [`Error::InvalidDate`] when the month or the day does not exist.
    ///
    /// # Example
    ///
    /// ```
    /// use pharaonic_hijri::{Error, HijriDate};
    ///
    /// assert!(HijriDate::new(1445, 1, 30).is_ok());
    /// assert_eq!(HijriDate::new(1445, 2, 30), Err(Error::InvalidDate));
    /// assert_eq!(HijriDate::new(0, 1, 1), Err(Error::OutOfRange));
    /// ```
    pub fn new(year: i16, month: i8, day: i8) -> Result<Self, Error> {
        if !(1..=9999).contains(&year) {
            return Err(Error::OutOfRange);
        }

        if !(1..=12).contains(&month) || day < 1 || day > calendar::days_in_month(year, month) {
            return Err(Error::InvalidDate);
        }

        Ok(Self { year, month, day })
    }

    /// Converts a Gregorian date with the default adjustment of one day back
    /// ([`Converter::DEFAULT_ADJUSTMENT`]).
    ///
    /// The date is a `Date`, a `DateTime` or a `ZonedDateTime` (read in its
    /// own time zone). A [`jiff::Timestamp`], such as a model's `created_at`,
    /// has no date until a time zone is chosen:
    /// `HijriDate::from_gregorian(timestamp.to_zoned_datetime(tz))`.
    ///
    /// Use a [`Converter`] for another adjustment.
    ///
    /// # Errors
    ///
    /// Returns [`Error::OutOfRange`] for a Gregorian date before July 622.
    ///
    /// # Example
    ///
    /// ```
    /// use jiff::{Timestamp, civil::date, tz::TimeZone};
    /// use pharaonic_hijri::HijriDate;
    ///
    /// assert_eq!(HijriDate::from_gregorian(date(2024, 3, 11))?.to_string(), "1445-09-01");
    ///
    /// let created_at: Timestamp = "2024-03-10T23:30:00Z".parse().unwrap();
    /// let cairo = TimeZone::get("Africa/Cairo").unwrap();
    ///
    /// assert_eq!(HijriDate::from_gregorian(created_at.to_zoned_datetime(cairo))?.to_string(), "1445-09-01");
    /// # Ok::<(), pharaonic_hijri::Error>(())
    /// ```
    pub fn from_gregorian(date: impl Into<civil::Date>) -> Result<Self, Error> {
        Converter::default().to_hijri(date)
    }

    /// Converts the date to a Gregorian date with the default adjustment
    /// ([`Converter::DEFAULT_ADJUSTMENT`]).
    ///
    /// Use a [`Converter`] for another adjustment, and `jiff` to add a time:
    /// `date.to_gregorian()?.at(13, 30, 0, 0)`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::OutOfRange`] when the Gregorian date is after the year
    /// 9999, the end of [`civil::Date`].
    ///
    /// # Example
    ///
    /// ```
    /// use jiff::civil::date;
    /// use pharaonic_hijri::HijriDate;
    ///
    /// assert_eq!(HijriDate::new(1445, 9, 1)?.to_gregorian()?, date(2024, 3, 11));
    /// # Ok::<(), pharaonic_hijri::Error>(())
    /// ```
    pub fn to_gregorian(self) -> Result<civil::Date, Error> {
        Converter::default().to_gregorian(self)
    }

    /// Returns the year.
    ///
    /// # Example
    ///
    /// ```
    /// use pharaonic_hijri::HijriDate;
    ///
    /// assert_eq!(HijriDate::new(1445, 9, 11)?.year(), 1445);
    /// # Ok::<(), pharaonic_hijri::Error>(())
    /// ```
    #[must_use]
    pub const fn year(self) -> i16 {
        self.year
    }

    /// Returns the month, from 1 (Muharram) to 12 (Dhu Al-Hijjah).
    ///
    /// # Example
    ///
    /// ```
    /// use pharaonic_hijri::HijriDate;
    ///
    /// assert_eq!(HijriDate::new(1445, 9, 11)?.month(), 9);
    /// # Ok::<(), pharaonic_hijri::Error>(())
    /// ```
    #[must_use]
    pub const fn month(self) -> i8 {
        self.month
    }

    /// Returns the day of the month.
    ///
    /// # Example
    ///
    /// ```
    /// use pharaonic_hijri::HijriDate;
    ///
    /// assert_eq!(HijriDate::new(1445, 9, 11)?.day(), 11);
    /// # Ok::<(), pharaonic_hijri::Error>(())
    /// ```
    #[must_use]
    pub const fn day(self) -> i8 {
        self.day
    }

    /// Returns the name of the month.
    ///
    /// # Example
    ///
    /// ```
    /// use pharaonic_hijri::{HijriDate, Language};
    ///
    /// let date = HijriDate::new(1445, 12, 1)?;
    ///
    /// assert_eq!(date.month_name(Language::Arabic), "ذو الحِجّة");
    /// assert_eq!(date.month_name(Language::English), "Dhu Al-Hijjah");
    /// # Ok::<(), pharaonic_hijri::Error>(())
    /// ```
    #[must_use]
    pub fn month_name(self, language: Language) -> &'static str {
        language.month_name(self.month)
    }

    /// Returns whether the year has 355 days.
    ///
    /// # Example
    ///
    /// ```
    /// use pharaonic_hijri::HijriDate;
    ///
    /// assert!(HijriDate::new(1445, 1, 1)?.is_leap_year());
    /// assert!(!HijriDate::new(1446, 1, 1)?.is_leap_year());
    /// # Ok::<(), pharaonic_hijri::Error>(())
    /// ```
    #[must_use]
    pub const fn is_leap_year(self) -> bool {
        calendar::is_leap_year(self.year)
    }

    /// Returns the number of days (29 or 30) of the month.
    ///
    /// # Example
    ///
    /// ```
    /// use pharaonic_hijri::HijriDate;
    ///
    /// assert_eq!(HijriDate::new(1445, 9, 1)?.days_in_month(), 30);
    /// assert_eq!(HijriDate::new(1445, 2, 1)?.days_in_month(), 29);
    /// # Ok::<(), pharaonic_hijri::Error>(())
    /// ```
    #[must_use]
    pub const fn days_in_month(self) -> i8 {
        calendar::days_in_month(self.year, self.month)
    }

    /// Returns the number of days (354 or 355) of the year.
    ///
    /// # Example
    ///
    /// ```
    /// use pharaonic_hijri::HijriDate;
    ///
    /// assert_eq!(HijriDate::new(1445, 9, 1)?.days_in_year(), 355);
    /// # Ok::<(), pharaonic_hijri::Error>(())
    /// ```
    #[must_use]
    pub const fn days_in_year(self) -> i16 {
        calendar::days_in_year(self.year)
    }

    /// Returns the day of the year, from 1 to 355.
    ///
    /// # Example
    ///
    /// ```
    /// use pharaonic_hijri::HijriDate;
    ///
    /// assert_eq!(HijriDate::new(1445, 1, 1)?.day_of_year(), 1);
    /// assert_eq!(HijriDate::new(1445, 9, 11)?.day_of_year(), 247);
    /// # Ok::<(), pharaonic_hijri::Error>(())
    /// ```
    #[must_use]
    pub fn day_of_year(self) -> i16 {
        let days_before: i16 = (1..self.month)
            .map(|month| i16::from(calendar::days_in_month(self.year, month)))
            .sum();

        days_before + i16::from(self.day)
    }

    /// Adds days, which may be negative.
    ///
    /// # Errors
    ///
    /// Returns [`Error::OutOfRange`] when the result is outside the supported
    /// range.
    ///
    /// # Example
    ///
    /// ```
    /// use pharaonic_hijri::HijriDate;
    ///
    /// let date = HijriDate::new(1445, 2, 29)?;
    ///
    /// assert_eq!(date.checked_add_days(1)?.to_string(), "1445-03-01");
    /// assert_eq!(date.checked_add_days(-29)?.to_string(), "1445-01-30");
    /// # Ok::<(), pharaonic_hijri::Error>(())
    /// ```
    pub fn checked_add_days(self, days: i32) -> Result<Self, Error> {
        Self::from_julian_day(self.to_julian_day() + i64::from(days))
    }

    /// Adds months, which may be negative.
    ///
    /// The day is kept when the target month has it; otherwise the result is
    /// the last day of that month (1445-01-30 plus one month is 1445-02-29).
    /// This is `addMonthsNoOverflow()` in `php-hijri`, and how `jiff` adds
    /// months.
    ///
    /// # Errors
    ///
    /// Returns [`Error::OutOfRange`] when the result is outside the supported
    /// range.
    ///
    /// # Example
    ///
    /// ```
    /// use pharaonic_hijri::HijriDate;
    ///
    /// let date = HijriDate::new(1445, 1, 30)?;
    ///
    /// assert_eq!(date.checked_add_months(1)?.to_string(), "1445-02-29");
    /// assert_eq!(date.checked_add_months(-1)?.to_string(), "1444-12-29");
    /// # Ok::<(), pharaonic_hijri::Error>(())
    /// ```
    pub fn checked_add_months(self, months: i32) -> Result<Self, Error> {
        self.add_months(i64::from(months))
    }

    /// Adds years, which may be negative, keeping the month and the day as
    /// [`checked_add_months`](Self::checked_add_months) does.
    ///
    /// # Errors
    ///
    /// Returns [`Error::OutOfRange`] when the result is outside the supported
    /// range.
    ///
    /// # Example
    ///
    /// ```
    /// use pharaonic_hijri::HijriDate;
    ///
    /// // 1445 is a leap year; Dhu Al-Hijjah 1446 has 29 days.
    /// let date = HijriDate::new(1445, 12, 30)?;
    ///
    /// assert_eq!(date.checked_add_years(1)?.to_string(), "1446-12-29");
    /// # Ok::<(), pharaonic_hijri::Error>(())
    /// ```
    pub fn checked_add_years(self, years: i32) -> Result<Self, Error> {
        self.add_months(i64::from(years) * 12)
    }

    /// Returns the number of days from this date to `other`, negative when
    /// `other` is earlier.
    ///
    /// # Example
    ///
    /// ```
    /// use pharaonic_hijri::HijriDate;
    ///
    /// let start = HijriDate::new(1445, 9, 1)?;
    ///
    /// assert_eq!(start.days_until(HijriDate::new(1445, 10, 1)?), 30);
    /// assert_eq!(start.days_until(HijriDate::new(1445, 8, 1)?), -29);
    /// # Ok::<(), pharaonic_hijri::Error>(())
    /// ```
    #[must_use]
    #[expect(
        clippy::missing_panics_doc,
        reason = "never panics: the supported range spans about 3.5 million days"
    )]
    pub fn days_until(self, other: Self) -> i32 {
        i32::try_from(other.to_julian_day() - self.to_julian_day())
            .expect("the supported range spans fewer than i32::MAX days")
    }

    /// Returns the number of whole months from this date to `other`, negative
    /// when `other` is earlier.
    ///
    /// A month is whole when adding it with
    /// [`checked_add_months`](Self::checked_add_months) does not pass `other`.
    ///
    /// # Example
    ///
    /// ```
    /// use pharaonic_hijri::HijriDate;
    ///
    /// let start = HijriDate::new(1445, 9, 1)?;
    ///
    /// assert_eq!(start.months_until(HijriDate::new(1445, 10, 1)?), 1);
    /// assert_eq!(start.months_until(HijriDate::new(1445, 9, 30)?), 0);
    /// assert_eq!(start.months_until(HijriDate::new(1444, 9, 1)?), -12);
    /// # Ok::<(), pharaonic_hijri::Error>(())
    /// ```
    #[must_use]
    #[expect(
        clippy::missing_panics_doc,
        reason = "never panics: a month between two supported dates is supported"
    )]
    pub fn months_until(self, other: Self) -> i32 {
        let mut months = (i32::from(other.year) - i32::from(self.year)) * 12
            + i32::from(other.month)
            - i32::from(self.month);

        let reached = self
            .add_months(i64::from(months))
            .expect("a month between two supported dates is supported");

        if months > 0 && reached > other {
            months -= 1;
        } else if months < 0 && reached < other {
            months += 1;
        }

        months
    }

    /// Returns the number of whole years from this date to `other`, negative
    /// when `other` is earlier.
    ///
    /// # Example
    ///
    /// ```
    /// use pharaonic_hijri::HijriDate;
    ///
    /// let birthday = HijriDate::new(1410, 6, 4)?;
    ///
    /// assert_eq!(birthday.years_until(HijriDate::new(1448, 4, 25)?), 37);
    /// assert_eq!(birthday.years_until(HijriDate::new(1448, 6, 4)?), 38);
    /// # Ok::<(), pharaonic_hijri::Error>(())
    /// ```
    #[must_use]
    pub fn years_until(self, other: Self) -> i32 {
        self.months_until(other) / 12
    }

    /// Formats the date with `strftime`-style directives.
    ///
    /// | Directive | Output |
    /// |---|---|
    /// | `%Y` | year, at least four digits: `1445` |
    /// | `%y` | last two digits of the year: `45` |
    /// | `%m` / `%-m` | month: `09` / `9` |
    /// | `%d` / `%-d` / `%e` | day: `05` / `5` / ` 5` |
    /// | `%j` | day of the year, three digits: `247` |
    /// | `%B` | month name in `language`: `Ramadan` |
    /// | `%%` | a literal `%` |
    ///
    /// Weekday directives are not supported: the weekday belongs to the
    /// Gregorian date, which depends on the adjustment. Format it from the
    /// Gregorian date with `jiff`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::UnknownDirective`] for any other directive, or a `%`
    /// at the end of the format.
    ///
    /// # Example
    ///
    /// ```
    /// use pharaonic_hijri::{HijriDate, Language};
    ///
    /// let date = HijriDate::new(1445, 9, 5)?;
    ///
    /// assert_eq!(date.strftime("%-d %B %Y", Language::English)?, "5 Ramadan 1445");
    /// assert_eq!(date.strftime("%d %B %Y", Language::Arabic)?, "05 رَمضان 1445");
    /// # Ok::<(), pharaonic_hijri::Error>(())
    /// ```
    pub fn strftime(self, format: &str, language: Language) -> Result<String, Error> {
        strftime::format(self, format, language)
    }

    /// Returns the date for a Julian Day.
    pub(crate) fn from_julian_day(julian_day: i64) -> Result<Self, Error> {
        let (year, month, day) = calendar::julian_day_to_hijri(julian_day);

        let (Ok(year), Ok(month), Ok(day)) =
            (i16::try_from(year), i8::try_from(month), i8::try_from(day))
        else {
            return Err(Error::OutOfRange);
        };

        Self::new(year, month, day)
    }

    /// Returns the Julian Day of the date.
    pub(crate) fn to_julian_day(self) -> i64 {
        calendar::hijri_to_julian_day(self.year, self.month, self.day)
    }

    /// Adds months, keeping the day when the target month has it.
    fn add_months(self, months: i64) -> Result<Self, Error> {
        let total = i64::from(self.year) * 12 + i64::from(self.month) - 1 + months;
        let Ok(year) = i16::try_from(total.div_euclid(12)) else {
            return Err(Error::OutOfRange);
        };
        let month = i8::try_from(total.rem_euclid(12) + 1).expect("a remainder of 12 fits in i8");

        if !(1..=9999).contains(&year) {
            return Err(Error::OutOfRange);
        }

        Self::new(
            year,
            month,
            self.day.min(calendar::days_in_month(year, month)),
        )
    }
}

impl fmt::Display for HijriDate {
    /// Formats the date as `YYYY-MM-DD`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl FromStr for HijriDate {
    type Err = Error;

    /// Parses a `YYYY-MM-DD` date, such as `1445-09-01` or `1445-9-1`.
    ///
    /// Surrounding whitespace is ignored. Unlike `parseHijri()` in
    /// `php-hijri`, a time part is not accepted: add the time to the Gregorian
    /// date with `jiff`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Parse`] when the text is not in that format, and the
    /// errors of [`HijriDate::new`] when the date does not exist.
    fn from_str(text: &str) -> Result<Self, Error> {
        let mut parts = text.trim().split('-');

        let (Some(year), Some(month), Some(day), None) =
            (parts.next(), parts.next(), parts.next(), parts.next())
        else {
            return Err(Error::Parse);
        };

        let year = parse_number(year, 6)?;
        let month = parse_number(month, 2)?;
        let day = parse_number(day, 2)?;

        let Ok(year) = i16::try_from(year) else {
            return Err(Error::OutOfRange);
        };

        Self::new(
            year,
            i8::try_from(month).expect("two digits fit in i8"),
            i8::try_from(day).expect("two digits fit in i8"),
        )
    }
}

/// Parses one to `max_digits` ASCII digits.
fn parse_number(text: &str, max_digits: usize) -> Result<u32, Error> {
    if text.is_empty() || text.len() > max_digits || !text.bytes().all(|b| b.is_ascii_digit()) {
        return Err(Error::Parse);
    }

    text.parse().map_err(|_| Error::Parse)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_months_crosses_years_in_both_directions() {
        let date = HijriDate::new(1445, 12, 10).unwrap();

        assert_eq!(
            date.checked_add_months(1).unwrap().to_string(),
            "1446-01-10"
        );
        assert_eq!(
            date.checked_add_months(-12).unwrap().to_string(),
            "1444-12-10"
        );
        assert_eq!(
            date.checked_add_months(-25).unwrap().to_string(),
            "1443-11-10"
        );
    }

    #[test]
    fn add_months_stops_at_the_range() {
        assert_eq!(
            HijriDate::MIN.checked_add_months(-1),
            Err(Error::OutOfRange)
        );
        assert_eq!(HijriDate::MAX.checked_add_months(1), Err(Error::OutOfRange));
        assert_eq!(
            HijriDate::MAX.checked_add_years(i32::MAX),
            Err(Error::OutOfRange)
        );
        assert_eq!(HijriDate::MIN.checked_add_days(-1), Err(Error::OutOfRange));
        assert_eq!(HijriDate::MAX.checked_add_days(1), Err(Error::OutOfRange));
        assert_eq!(
            HijriDate::MAX.checked_add_days(i32::MAX),
            Err(Error::OutOfRange)
        );
    }

    #[test]
    fn the_range_spans_whole_days() {
        assert_eq!(
            HijriDate::MIN.checked_add_days(HijriDate::MIN.days_until(HijriDate::MAX)),
            Ok(HijriDate::MAX)
        );
    }
}
