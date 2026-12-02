## Hijri to Gregorian

Build a `HijriDate` from its parts with `HijriDate::new`, or parse it from a string, then call `to_gregorian` for a Jiff `civil::Date`.

```rust title="src/main.rs"
use jiff::civil::date;
use pharaonic_hijri::{Error, HijriDate};

fn main() -> Result<(), Error> {
    let eid = HijriDate::new(1445, 10, 1)?;

    assert_eq!(eid.to_gregorian()?, date(2024, 4, 10));

    let parsed: HijriDate = "1413-08-08".parse()?;

    assert_eq!(parsed.to_gregorian()?, date(1993, 2, 1));

    Ok(())
}
```

### Creating Dates

`HijriDate::new(year, month, day)` checks the date exists. Odd months have 30 days, even months 29, and Dhu Al-Hijjah (month 12) has 30 days in leap years.

```rust title="src/main.rs"
use pharaonic_hijri::{Error, HijriDate};

fn main() {
    assert!(HijriDate::new(1445, 1, 30).is_ok());
    assert_eq!(HijriDate::new(1445, 2, 30), Err(Error::InvalidDate)); // Safar 1445 has 29 days
    assert_eq!(HijriDate::new(1445, 13, 1), Err(Error::InvalidDate));
    assert_eq!(HijriDate::new(0, 1, 1), Err(Error::OutOfRange)); // years 1 to 9999
}
```

### Parsing Strings

`HijriDate` implements `FromStr` for `YYYY-MM-DD` strings. Single-digit months and days, and surrounding whitespace, are accepted:

```rust title="src/main.rs"
use pharaonic_hijri::{Error, HijriDate};

fn main() {
    assert_eq!("1445-09-01".parse::<HijriDate>(), HijriDate::new(1445, 9, 1));
    assert_eq!(" 1445-9-1 ".parse::<HijriDate>(), HijriDate::new(1445, 9, 1));
    assert_eq!("1445/09/01".parse::<HijriDate>(), Err(Error::Parse));
    assert_eq!("1445-02-30".parse::<HijriDate>(), Err(Error::InvalidDate));
}
```

### Adding a Time

The crate works with dates. Add the time on the Gregorian side with Jiff:

```rust title="src/main.rs"
use jiff::civil::date;
use pharaonic_hijri::HijriDate;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let iftar = "1445-09-01".parse::<HijriDate>()?.to_gregorian()?.at(18, 5, 0, 0);

    assert_eq!(iftar, date(2024, 3, 11).at(18, 5, 0, 0));

    Ok(())
}
```

:::info Range
Jiff dates end on December 31, 9999. A Hijri date that falls after it, from about 9666 AH, returns `Error::OutOfRange` from `to_gregorian`.
:::
