//! The public API of `HijriDate`, `Converter`, `Language` and `Error`.

use jiff::civil::date;
use jiff::tz::TimeZone;
use jiff::{Timestamp, ZonedDateTime};
use pharaonic_hijri::{Converter, Error, HijriDate, Language};

fn hijri(year: i16, month: i8, day: i8) -> HijriDate {
    HijriDate::new(year, month, day).unwrap()
}

#[test]
fn new_validates_every_part() {
    assert_eq!(HijriDate::new(0, 1, 1), Err(Error::OutOfRange));
    assert_eq!(HijriDate::new(-1, 1, 1), Err(Error::OutOfRange));
    assert_eq!(HijriDate::new(10000, 1, 1), Err(Error::OutOfRange));
    assert_eq!(HijriDate::new(1445, 0, 1), Err(Error::InvalidDate));
    assert_eq!(HijriDate::new(1445, 13, 1), Err(Error::InvalidDate));
    assert_eq!(HijriDate::new(1445, 1, 0), Err(Error::InvalidDate));
    assert_eq!(HijriDate::new(1445, 1, 31), Err(Error::InvalidDate));
    assert_eq!(HijriDate::new(1445, 2, 30), Err(Error::InvalidDate));
    assert_eq!(HijriDate::new(1, 1, 1), Ok(HijriDate::MIN));
    assert_eq!(HijriDate::new(9999, 12, 29), Ok(HijriDate::MAX));
    assert_eq!(HijriDate::new(9999, 12, 30), Err(Error::InvalidDate));
}

#[test]
fn from_gregorian_reads_the_date_in_its_time_zone() {
    let instant: Timestamp = "2024-03-10T22:30:00Z".parse().unwrap();

    let utc = HijriDate::from_gregorian(instant.to_zoned_datetime(TimeZone::UTC)).unwrap();
    let cairo = TimeZone::get("Africa/Cairo").unwrap();
    let in_cairo = HijriDate::from_gregorian(instant.to_zoned_datetime(cairo)).unwrap();

    assert_eq!(utc, hijri(1445, 8, 29));
    assert_eq!(in_cairo, hijri(1445, 9, 1));
}

#[test]
fn from_gregorian_accepts_dates_and_date_times() {
    let expected = hijri(1445, 9, 1);
    let zoned: ZonedDateTime = "2024-03-11T23:59:59[Asia/Riyadh]".parse().unwrap();

    assert_eq!(
        HijriDate::from_gregorian(date(2024, 3, 11)).unwrap(),
        expected
    );
    assert_eq!(
        HijriDate::from_gregorian(date(2024, 3, 11).at(23, 59, 59, 0)).unwrap(),
        expected
    );
    assert_eq!(HijriDate::from_gregorian(zoned).unwrap(), expected);
}

#[test]
fn the_range_ends() {
    assert_eq!(
        HijriDate::from_gregorian(date(622, 7, 18)),
        Err(Error::OutOfRange)
    );
    assert_eq!(
        HijriDate::from_gregorian(date(-9999, 1, 1)),
        Err(Error::OutOfRange)
    );
    assert_eq!(HijriDate::MIN.to_gregorian().unwrap(), date(622, 7, 19));
    assert_eq!(
        HijriDate::from_gregorian(date(622, 7, 19)).unwrap(),
        HijriDate::MIN
    );
    assert_eq!(HijriDate::MAX.to_gregorian(), Err(Error::OutOfRange));

    let last = HijriDate::from_gregorian(date(9999, 12, 31)).unwrap();

    assert_eq!(last.to_gregorian().unwrap(), date(9999, 12, 31));
    assert_eq!(
        last.checked_add_days(1).unwrap().to_gregorian(),
        Err(Error::OutOfRange)
    );
}

#[test]
fn large_adjustments_stay_in_range() {
    assert_eq!(
        Converter::new(i32::MAX).to_hijri(date(2024, 3, 11)),
        Err(Error::OutOfRange)
    );
    assert_eq!(
        Converter::new(i32::MIN).to_hijri(date(2024, 3, 11)),
        Err(Error::OutOfRange)
    );
    assert_eq!(
        Converter::new(i32::MIN).to_gregorian(hijri(1445, 9, 1)),
        Err(Error::OutOfRange)
    );
    assert_eq!(
        Converter::new(i32::MAX).to_gregorian(hijri(1445, 9, 1)),
        Err(Error::OutOfRange)
    );
}

#[test]
fn converter_defaults() {
    assert_eq!(
        Converter::default(),
        Converter::new(Converter::DEFAULT_ADJUSTMENT)
    );
    assert_eq!(Converter::default().adjustment(), -1);
}

#[test]
fn display_and_parse() {
    assert_eq!(hijri(7, 1, 5).to_string(), "0007-01-05");
    assert_eq!("7-1-5".parse::<HijriDate>(), Ok(hijri(7, 1, 5)));
    assert_eq!("\t1445-09-01\n".parse::<HijriDate>(), Ok(hijri(1445, 9, 1)));
    assert_eq!("001445-09-01".parse::<HijriDate>(), Ok(hijri(1445, 9, 1)));
    assert_eq!("99999-01-01".parse::<HijriDate>(), Err(Error::OutOfRange));
    assert_eq!("0000-01-01".parse::<HijriDate>(), Err(Error::OutOfRange));
    assert_eq!("1445-02-30".parse::<HijriDate>(), Err(Error::InvalidDate));

    for text in [
        "1445-09",
        "1445-09-01-01",
        "1445--09-01",
        "+1445-09-01",
        "-1445-09-01",
        "1445-009-01",
        "1445-09-001",
        "1445-٠٩-01",
        "1445 09 01",
        "1234567-01-01",
    ] {
        assert_eq!(text.parse::<HijriDate>(), Err(Error::Parse), "{text:?}");
    }

    for day in [HijriDate::MIN, hijri(1445, 9, 1), HijriDate::MAX] {
        assert_eq!(day.to_string().parse::<HijriDate>(), Ok(day));
    }
}

#[test]
fn ordering_is_chronological() {
    let mut dates = [
        hijri(1445, 9, 1),
        hijri(1444, 12, 29),
        hijri(1445, 1, 1),
        hijri(1445, 8, 29),
    ];
    dates.sort();

    assert_eq!(
        dates,
        [
            hijri(1444, 12, 29),
            hijri(1445, 1, 1),
            hijri(1445, 8, 29),
            hijri(1445, 9, 1)
        ]
    );
}

#[test]
fn month_names() {
    let arabic: Vec<_> = (1..=12)
        .map(|month| hijri(1445, month, 1).month_name(Language::Arabic))
        .collect();
    let english: Vec<_> = (1..=12)
        .map(|month| hijri(1445, month, 1).month_name(Language::English))
        .collect();

    assert_eq!(arabic[0], "مُحرَّم");
    assert_eq!(arabic[11], "ذو الحِجّة");
    assert_eq!(english[0], "Muharram");
    assert_eq!(english[6], "Rajab");
    assert_eq!(english[11], "Dhu Al-Hijjah");
}

#[test]
fn languages_parse_from_codes_and_names() {
    for text in ["ar", "AR", "arabic", " Arabic "] {
        assert_eq!(text.parse::<Language>(), Ok(Language::Arabic), "{text:?}");
    }

    for text in ["en", "EN", "english", "\tEnglish\n"] {
        assert_eq!(text.parse::<Language>(), Ok(Language::English), "{text:?}");
    }

    for text in ["", "fr", "ara", "en-US", "arab ic"] {
        assert_eq!(
            text.parse::<Language>(),
            Err(Error::UnknownLanguage),
            "{text:?}"
        );
    }

    assert_eq!(
        Error::UnknownLanguage.to_string(),
        "unknown language, expected ar or en"
    );
}

#[test]
fn months_until_counts_whole_months() {
    // 1445-01-30 plus one month is 1445-02-29, the last day of Safar.
    assert_eq!(hijri(1445, 1, 30).months_until(hijri(1445, 2, 29)), 1);
    assert_eq!(hijri(1445, 1, 30).months_until(hijri(1445, 2, 28)), 0);
    assert_eq!(hijri(1445, 1, 30).months_until(hijri(1445, 3, 29)), 1);
    assert_eq!(hijri(1445, 3, 30).months_until(hijri(1445, 2, 29)), -1);
    assert_eq!(hijri(1445, 3, 1).months_until(hijri(1445, 2, 2)), 0);
    assert_eq!(hijri(1445, 9, 1).months_until(hijri(1445, 9, 1)), 0);
    assert_eq!(HijriDate::MIN.months_until(HijriDate::MAX), 9999 * 12 - 1);
    assert_eq!(HijriDate::MAX.years_until(HijriDate::MIN), -9998);
}

#[test]
fn days_until_is_antisymmetric() {
    let a = hijri(1400, 1, 1);
    let b = hijri(1445, 9, 11);

    assert_eq!(a.days_until(b), -b.days_until(a));
    assert_eq!(a.checked_add_days(a.days_until(b)), Ok(b));
}

#[test]
fn errors_display_in_lowercase() {
    let errors = [
        Error::InvalidDate,
        Error::OutOfRange,
        Error::Parse,
        Error::UnknownDirective,
    ];

    for error in errors {
        let message = error.to_string();
        let error: &dyn std::error::Error = &error;

        assert!(message.chars().next().unwrap().is_lowercase());
        assert!(!message.ends_with('.'));
        assert!(error.source().is_none());
    }
}

#[cfg(feature = "serde")]
#[test]
fn serde_uses_the_date_string() {
    let date = hijri(1445, 9, 1);

    assert_eq!(serde_json::to_string(&date).unwrap(), "\"1445-09-01\"");
    assert_eq!(
        serde_json::from_str::<HijriDate>("\"1445-09-01\"").unwrap(),
        date
    );

    let error = serde_json::from_str::<HijriDate>("\"1445-02-30\"").unwrap_err();
    assert!(error.to_string().contains("invalid hijri date"));

    let error = serde_json::from_str::<HijriDate>("14450901").unwrap_err();
    assert!(
        error
            .to_string()
            .contains("a Hijri date in the YYYY-MM-DD format")
    );
}
