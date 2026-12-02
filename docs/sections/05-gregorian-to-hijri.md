## Gregorian to Hijri

`HijriDate::from_gregorian` accepts any Jiff value that has a date: a `civil::Date`, a `civil::DateTime`, or a `ZonedDateTime`, which is read in its own time zone. A `Converter` has the same input in `to_hijri`.

```rust title="src/main.rs"
use jiff::civil::date;
use jiff::ZonedDateTime;
use pharaonic_hijri::HijriDate;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let expected = HijriDate::new(1445, 9, 1)?;

    // A date.
    assert_eq!(HijriDate::from_gregorian(date(2024, 3, 11))?, expected);

    // A date and time: the time doesn't change the day.
    assert_eq!(HijriDate::from_gregorian(date(2024, 3, 11).at(23, 59, 0, 0))?, expected);

    // A zoned date and time, read in its own time zone.
    let zoned: ZonedDateTime = "2024-03-11T08:00[Asia/Riyadh]".parse()?;

    assert_eq!(HijriDate::from_gregorian(zoned)?, expected);

    Ok(())
}
```

### Timestamps and created_at

A `jiff::Timestamp` is an instant, the same everywhere in the world, so it has no date until you pick a time zone. That's why `from_gregorian` doesn't accept one: the compiler asks you to choose. Read it in the time zone your users live in:

```rust title="src/main.rs"
use jiff::tz::TimeZone;
use jiff::Timestamp;
use pharaonic_hijri::HijriDate;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 22:30 UTC on March 10 is already March 11 in Cairo.
    let created_at: Timestamp = "2024-03-10T22:30:00Z".parse()?;

    let in_utc = HijriDate::from_gregorian(created_at.to_zoned_datetime(TimeZone::UTC))?;
    let in_cairo = HijriDate::from_gregorian(created_at.to_zoned_datetime(TimeZone::get("Africa/Cairo")?))?;

    assert_eq!(in_utc.to_string(), "1445-08-29");
    assert_eq!(in_cairo.to_string(), "1445-09-01");

    Ok(())
}
```

### Range

Hijri dates start on 1 Muharram 1 AH, July 19, 622 with the default adjustment. An earlier Gregorian date returns `Error::OutOfRange`.

```rust title="src/main.rs"
use jiff::civil::date;
use pharaonic_hijri::{Error, HijriDate};

fn main() {
    assert_eq!(HijriDate::from_gregorian(date(622, 7, 19)), Ok(HijriDate::MIN));
    assert_eq!(HijriDate::from_gregorian(date(600, 1, 1)), Err(Error::OutOfRange));
}
```
