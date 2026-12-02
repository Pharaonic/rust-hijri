use jiff::civil;

use crate::calendar;
use crate::{Error, HijriDate};

/// Converts between Gregorian and Hijri dates with an adjustment in days.
///
/// The tabular Hijri calendar can differ from the locally observed one by a
/// day or two. The adjustment moves the Gregorian date by that many days
/// before it is read as a Hijri date, and back again in the other direction.
/// The default is [`Converter::DEFAULT_ADJUSTMENT`] (`-1`), the same as
/// `php-hijri`, and is what [`HijriDate::from_gregorian`] and
/// [`HijriDate::to_gregorian`] use.
///
/// # Example
///
/// ```
/// use jiff::civil::date;
/// use pharaonic_hijri::{Converter, HijriDate};
///
/// let converter = Converter::new(0);
/// let hijri = converter.to_hijri(date(2024, 3, 10))?;
///
/// assert_eq!(hijri, HijriDate::new(1445, 9, 1)?);
/// assert_eq!(converter.to_gregorian(hijri)?, date(2024, 3, 10));
/// # Ok::<(), pharaonic_hijri::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Converter {
    adjustment: i32,
}

impl Converter {
    /// The default adjustment in days, the same as `php-hijri`.
    pub const DEFAULT_ADJUSTMENT: i32 = -1;

    /// Creates a converter with an adjustment in days.
    ///
    /// # Example
    ///
    /// ```
    /// use pharaonic_hijri::Converter;
    ///
    /// assert_eq!(Converter::new(-2).adjustment(), -2);
    /// ```
    #[must_use]
    pub const fn new(adjustment: i32) -> Self {
        Self { adjustment }
    }

    /// Returns the adjustment in days.
    ///
    /// # Example
    ///
    /// ```
    /// use pharaonic_hijri::Converter;
    ///
    /// assert_eq!(Converter::default().adjustment(), -1);
    /// ```
    #[must_use]
    pub const fn adjustment(self) -> i32 {
        self.adjustment
    }

    /// Converts a Gregorian date to a Hijri date.
    ///
    /// The date is any value that `jiff` turns into a [`civil::Date`]: a
    /// `Date`, a `DateTime` or a `ZonedDateTime` (read in its own time zone).
    /// A [`jiff::Timestamp`] has no date until a time zone is chosen, so
    /// convert it first, for example
    /// `converter.to_hijri(timestamp.to_zoned_datetime(tz))`.
    ///
    /// # Errors
    ///
    /// Returns [`Error::OutOfRange`] when the Hijri date is outside years 1 to
    /// 9999 (a Gregorian date before July 622).
    ///
    /// # Example
    ///
    /// ```
    /// use jiff::civil::date;
    /// use pharaonic_hijri::Converter;
    ///
    /// let hijri = Converter::default().to_hijri(date(2024, 3, 11))?;
    ///
    /// assert_eq!(hijri.to_string(), "1445-09-01");
    /// # Ok::<(), pharaonic_hijri::Error>(())
    /// ```
    pub fn to_hijri(self, date: impl Into<civil::Date>) -> Result<HijriDate, Error> {
        let date = date.into();
        let julian_day = calendar::gregorian_to_julian_day(date.year(), date.month(), date.day())
            + i64::from(self.adjustment);

        HijriDate::from_julian_day(julian_day)
    }

    /// Converts a Hijri date to a Gregorian date.
    ///
    /// # Errors
    ///
    /// Returns [`Error::OutOfRange`] when the Gregorian date is outside the
    /// range of [`civil::Date`] (after the year 9999).
    ///
    /// # Example
    ///
    /// ```
    /// use jiff::civil::date;
    /// use pharaonic_hijri::{Converter, HijriDate};
    ///
    /// let gregorian = Converter::default().to_gregorian(HijriDate::new(1445, 9, 1)?)?;
    ///
    /// assert_eq!(gregorian, date(2024, 3, 11));
    /// # Ok::<(), pharaonic_hijri::Error>(())
    /// ```
    pub fn to_gregorian(self, date: HijriDate) -> Result<civil::Date, Error> {
        let julian_day = date.to_julian_day() - i64::from(self.adjustment);
        let (year, month, day) = calendar::julian_day_to_gregorian(julian_day);

        let (Ok(year), Ok(month), Ok(day)) =
            (i16::try_from(year), i8::try_from(month), i8::try_from(day))
        else {
            return Err(Error::OutOfRange);
        };

        civil::Date::new(year, month, day).map_err(|_| Error::OutOfRange)
    }
}

impl Default for Converter {
    /// Returns a converter with [`Converter::DEFAULT_ADJUSTMENT`].
    fn default() -> Self {
        Self::new(Self::DEFAULT_ADJUSTMENT)
    }
}
