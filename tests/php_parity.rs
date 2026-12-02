//! The same inputs and expected outputs as `php-hijri`, so any drift between
//! the two libraries fails here.

use jiff::civil::{Date, date};
use pharaonic_hijri::{Converter, Error, HijriDate, Language};

fn hijri(text: &str) -> HijriDate {
    text.parse().unwrap()
}

fn gregorian(text: &str) -> Date {
    text.parse().unwrap()
}

#[test]
fn conversions_sampled_from_php_hijri() {
    let fixture = include_str!("fixtures/php-parity.txt");
    let mut checked = 0;

    for line in fixture.lines().filter(|line| !line.starts_with('#')) {
        let [day, adjusted, unadjusted] = line.split(' ').collect::<Vec<_>>()[..] else {
            panic!("bad fixture line: {line}");
        };
        let day = gregorian(day);

        assert_eq!(
            Converter::new(-1).to_hijri(day).unwrap().to_string(),
            adjusted,
            "{day}, -1"
        );
        assert_eq!(
            Converter::new(0).to_hijri(day).unwrap().to_string(),
            unadjusted,
            "{day}, 0"
        );
        assert_eq!(
            Converter::new(-1).to_gregorian(hijri(adjusted)).unwrap(),
            day,
            "{adjusted}, -1"
        );
        assert_eq!(
            Converter::new(0).to_gregorian(hijri(unadjusted)).unwrap(),
            day,
            "{unadjusted}, 0"
        );
        checked += 1;
    }

    assert!(checked > 3000);
}

#[test]
fn converter_tests() {
    // GregorianToHijriConverterTest and HijriTest.
    assert_eq!(
        HijriDate::from_gregorian(date(1993, 2, 1)).unwrap(),
        hijri("1413-08-08")
    );
    assert_ne!(
        Converter::new(-1).to_hijri(date(1993, 2, 1)),
        Converter::new(0).to_hijri(date(1993, 2, 1))
    );
    assert_eq!(
        hijri("1413-08-08").to_gregorian().unwrap(),
        date(1993, 2, 1)
    );

    // HijriRoundTripTest: the 30th of Dhu Al-Hijjah follows the leap years.
    assert!(HijriDate::new(1425, 12, 30).is_ok());
    assert_eq!(HijriDate::new(1426, 12, 30), Err(Error::InvalidDate));
    assert_eq!(
        Converter::new(0).to_gregorian(hijri("1425-12-30")).unwrap(),
        date(2005, 2, 9)
    );
    assert_eq!(
        Converter::new(0).to_gregorian(hijri("1426-01-01")).unwrap(),
        date(2005, 2, 10)
    );

    // HijriRegressionTest: an adjustment of one day forward.
    assert_eq!(
        Converter::new(1).to_hijri(date(2024, 3, 11)).unwrap(),
        hijri("1445-09-03")
    );
}

#[test]
fn every_day_from_1900_to_2100_converts_back() {
    // HijriRoundTripTest.
    let mut day = date(1900, 1, 1);

    while day <= date(2100, 12, 31) {
        for adjustment in [0, -1] {
            let converter = Converter::new(adjustment);

            assert_eq!(
                converter
                    .to_gregorian(converter.to_hijri(day).unwrap())
                    .unwrap(),
                day
            );
        }

        day = day.tomorrow().unwrap();
    }
}

#[test]
fn hijri_values() {
    // HijriDateMathTest: "Hijri values".
    let date = HijriDate::from_gregorian(date(2024, 3, 21)).unwrap();

    assert_eq!((date.year(), date.month(), date.day()), (1445, 9, 11));
    assert_eq!(date.days_in_month(), 30);
    assert_eq!(date.day_of_year(), 247);
    assert_eq!(date.days_in_year(), 355);
    assert!(date.is_leap_year());
    assert_eq!(date.month_name(Language::English), "Ramadan");
    assert!(
        !HijriDate::from_gregorian(jiff::civil::date(2024, 7, 8))
            .unwrap()
            .is_leap_year()
    );
}

#[test]
fn month_math() {
    // HijriDateMathTest: "month math from the report" and "overflow of the 30th day".
    let date = HijriDate::from_gregorian(date(2023, 9, 15)).unwrap();

    assert_eq!(date, hijri("1445-02-29"));
    assert_eq!(date.checked_add_months(1).unwrap(), hijri("1445-03-29"));
    assert_eq!(date.checked_add_months(-1).unwrap(), hijri("1445-01-29"));
    assert_eq!(date.checked_add_years(1).unwrap(), hijri("1446-02-29"));
    assert_eq!(date.checked_add_days(1).unwrap(), hijri("1445-03-01"));

    let date = HijriDate::from_gregorian(jiff::civil::date(2023, 8, 17)).unwrap();

    assert_eq!(date, hijri("1445-01-30"));
    assert_eq!(date.checked_add_months(1).unwrap(), hijri("1445-02-29"));

    let date = HijriDate::from_gregorian(jiff::civil::date(2024, 7, 7)).unwrap();

    assert_eq!(date, hijri("1445-12-30"));
    assert_eq!(date.checked_add_years(1).unwrap(), hijri("1446-12-29"));
}

#[test]
fn day_math_follows_the_gregorian_days() {
    // Adding days in the Hijri calendar matches adding them to the Gregorian date.
    let mut day = date(2022, 1, 1);

    while day <= date(2025, 12, 31) {
        let hijri = HijriDate::from_gregorian(day).unwrap();

        for days in [-400, -30, -1, 1, 29, 30, 355, 1000] {
            let expected =
                HijriDate::from_gregorian(day.checked_add(jiff::Span::new().days(days)).unwrap());

            assert_eq!(hijri.checked_add_days(days), expected, "{day} {days:+}");
        }

        day = day.checked_add(jiff::Span::new().days(5)).unwrap();
    }
}

#[test]
fn differences_in_months_and_years() {
    // HijriDateMathTest: "differences in Hijri months and years".
    let start = HijriDate::from_gregorian(date(2024, 3, 11)).unwrap();
    let at = |text: &str| HijriDate::from_gregorian(gregorian(text)).unwrap();

    assert_eq!(start.months_until(start.checked_add_years(1).unwrap()), 12);
    assert_eq!(start.months_until(at("2024-04-10")), 1);
    assert_eq!(start.months_until(at("2024-04-09")), 0);
    assert_eq!(start.months_until(at("2025-03-01")), 12);
    assert_eq!(start.years_until(at("2057-03-11")), 34);
    assert_eq!(start.years_until(at("2056-03-11")), 32);
    assert_eq!(start.years_until(start.checked_add_years(1).unwrap()), 1);
    assert_eq!(at("2025-03-01").years_until(start), -1);

    // The age on 2026-10-07 of someone born on 1990-01-01 (1410-06-04).
    assert_eq!(at("1990-01-01").years_until(at("2026-10-07")), 37);
}

#[test]
fn parsing() {
    // HijriEdgeCasesTest: parseHijri() without the time part.
    assert_eq!(
        " 1445-09-01 "
            .parse::<HijriDate>()
            .unwrap()
            .to_gregorian()
            .unwrap(),
        date(2024, 3, 11)
    );

    for text in ["1445/09/01", "1445-09-01 20", "1445-09-01 20:15:07.5", ""] {
        assert_eq!(text.parse::<HijriDate>(), Err(Error::Parse), "{text:?}");
    }

    assert_eq!("1445-13-01".parse::<HijriDate>(), Err(Error::InvalidDate));
}
