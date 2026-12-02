//! The tabular Hijri calendar and Julian Day arithmetic shared by every
//! conversion.
//!
//! The formulas are those of `php-hijri`, so that the same Gregorian date gives
//! the same Hijri date in both libraries.

/// The Julian Day of 1 Muharram 1 AH in this calendar.
const HIJRI_EPOCH: i64 = 1_948_439;

/// The average Hijri year in days: 10631 days per 30-year cycle.
const YEAR: f64 = 10631.0 / 30.0;

/// The shift that places the leap years on 2, 5, 7, 10, 13, 15, 18, 21, 24, 26
/// and 29 of each 30-year cycle.
const SHIFT: f64 = 8.01 / 60.0;

/// Returns whether the Hijri year has 355 days.
///
/// Leap years are 2, 5, 7, 10, 13, 15, 18, 21, 24, 26 and 29 of each 30-year
/// cycle.
pub(crate) const fn is_leap_year(year: i16) -> bool {
    (11 * year as i32 + 15).rem_euclid(30) < 11
}

/// Returns the number of days (29 or 30) of a Hijri month.
pub(crate) const fn days_in_month(year: i16, month: i8) -> i8 {
    if month == 12 {
        if is_leap_year(year) { 30 } else { 29 }
    } else if month % 2 == 1 {
        30
    } else {
        29
    }
}

/// Returns the number of days (354 or 355) of a Hijri year.
pub(crate) const fn days_in_year(year: i16) -> i16 {
    if is_leap_year(year) { 355 } else { 354 }
}

/// Returns the Julian Day of a valid Hijri date.
pub(crate) fn hijri_to_julian_day(year: i16, month: i8, day: i8) -> i64 {
    let (year, month, day) = (i64::from(year), i64::from(month), i64::from(day));

    // ceil(29.5 * (month - 1)) without floating point.
    let days_before_month = (59 * (month - 1) + 1) / 2;
    // Days before the year count the same leap years as is_leap_year().
    let days_before_year = (year - 1) * 354 + (4 + 11 * year) / 30;

    day + days_before_month + days_before_year + HIJRI_EPOCH - 1
}

/// Returns the Hijri (year, month, day) of a Julian Day.
///
/// This is the floating-point algorithm of `php-hijri`, kept as it is so both
/// libraries give the same result for the same day.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    reason = "the values are whole numbers far below 2^52, as in php-hijri"
)]
pub(crate) fn julian_day_to_hijri(julian_day: i64) -> (i64, i64, i64) {
    let mut z = julian_day - 1_948_084;
    let cycle = (z as f64 / 10631.0).floor() as i64;
    z -= 10631 * cycle;

    let j = ((z as f64 - SHIFT) / YEAR).floor() as i64;
    let z = z as f64 - (j as f64 * YEAR + SHIFT).floor();

    let year = 30 * cycle + j;
    let month = ((z + 28.5001) / 29.5).floor() as i64;
    let month = if month == 13 { 12 } else { month };
    let day = (z - (29.5001 * month as f64 - 29.0).floor()) as i64;

    (year, month, day)
}

/// Returns the Julian Day of a proleptic Gregorian date.
///
/// Divisions truncate as PHP's `intdiv()` does; the result is exact for every
/// date from year 1, which covers the Hijri calendar.
pub(crate) fn gregorian_to_julian_day(year: i16, month: i8, day: i8) -> i64 {
    let (year, month, day) = (i64::from(year), i64::from(month), i64::from(day));
    let a = (14 - month) / 12;
    let y = year + 4800 - a;
    let m = month + 12 * a - 3;

    day + (153 * m + 2) / 5 + 365 * y + y / 4 - y / 100 + y / 400 - 32045
}

/// Returns the proleptic Gregorian (year, month, day) of a Julian Day.
#[expect(
    clippy::many_single_char_names,
    reason = "the letters of the published Fliegel and Van Flandern algorithm, as in php-hijri"
)]
pub(crate) fn julian_day_to_gregorian(julian_day: i64) -> (i64, i64, i64) {
    let a = julian_day + 32044;
    let b = (4 * a + 3) / 146_097;
    let c = a - (146_097 * b) / 4;
    let d = (4 * c + 3) / 1461;
    let e = c - (1461 * d) / 4;
    let m = (5 * e + 2) / 153;

    let day = e - (153 * m + 2) / 5 + 1;
    let month = m + 3 - 12 * (m / 10);
    let year = 100 * b + d - 4800 + m / 10;

    (year, month, day)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leap_years_follow_the_30_year_cycle() {
        let leap: Vec<i16> = (1..=30).filter(|&year| is_leap_year(year)).collect();

        assert_eq!(leap, [2, 5, 7, 10, 13, 15, 18, 21, 24, 26, 29]);
    }

    #[test]
    fn a_30_year_cycle_has_10631_days() {
        let days: i32 = (1..=30).map(|year| i32::from(days_in_year(year))).sum();

        assert_eq!(days, 10631);
    }

    #[test]
    fn month_lengths_add_up_to_the_year() {
        for year in 1..=60 {
            let days: i16 = (1..=12)
                .map(|month| i16::from(days_in_month(year, month)))
                .sum();

            assert_eq!(days, days_in_year(year), "year {year}");
        }
    }

    #[test]
    fn julian_day_round_trips_the_gregorian_calendar() {
        // The values of php-hijri's JulianDayService test.
        assert_eq!(gregorian_to_julian_day(2000, 1, 1), 2_451_545);
        assert_eq!(julian_day_to_gregorian(2_451_545), (2000, 1, 1));

        for julian_day in
            (gregorian_to_julian_day(1, 1, 1)..=gregorian_to_julian_day(9999, 12, 31)).step_by(7)
        {
            let (year, month, day) = julian_day_to_gregorian(julian_day);
            let date = jiff::civil::date(
                i16::try_from(year).unwrap(),
                i8::try_from(month).unwrap(),
                i8::try_from(day).unwrap(),
            );

            assert_eq!(
                gregorian_to_julian_day(date.year(), date.month(), date.day()),
                julian_day
            );
        }
    }

    #[test]
    fn every_hijri_day_round_trips() {
        let mut expected = hijri_to_julian_day(1, 1, 1);

        for year in 1..=9999 {
            for month in 1..=12 {
                for day in 1..=days_in_month(year, month) {
                    let julian_day = hijri_to_julian_day(year, month, day);

                    assert_eq!(julian_day, expected, "{year}-{month}-{day}");
                    assert_eq!(
                        julian_day_to_hijri(julian_day),
                        (i64::from(year), i64::from(month), i64::from(day)),
                        "{year}-{month}-{day}"
                    );
                    expected += 1;
                }
            }
        }
    }
}
