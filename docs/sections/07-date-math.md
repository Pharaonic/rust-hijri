## Date Math

Arithmetic happens in the Hijri calendar and returns a new date. Each method returns `Error::OutOfRange` instead of panicking when the result would leave the supported range.

### Adding Days, Months and Years

```rust title="src/main.rs"
use pharaonic_hijri::{Error, HijriDate};

fn main() -> Result<(), Error> {
    let date = HijriDate::new(1445, 2, 29)?;

    assert_eq!(date.checked_add_days(1)?.to_string(), "1445-03-01");
    assert_eq!(date.checked_add_days(-29)?.to_string(), "1445-01-30");
    assert_eq!(date.checked_add_months(1)?.to_string(), "1445-03-29");
    assert_eq!(date.checked_add_years(-1)?.to_string(), "1444-02-29");

    Ok(())
}
```

Pass a negative number to go back.

### The End of the Month

When the target month is shorter than the day, the result is the last day of that month instead of spilling into the next one. Jiff adds Gregorian months the same way.

```rust title="src/main.rs"
use pharaonic_hijri::{Error, HijriDate};

fn main() -> Result<(), Error> {
    // Muharram has 30 days, Safar 29.
    assert_eq!(HijriDate::new(1445, 1, 30)?.checked_add_months(1)?.to_string(), "1445-02-29");

    // 1445 is a leap year: Dhu Al-Hijjah 1445 has 30 days, 1446 has 29.
    assert_eq!(HijriDate::new(1445, 12, 30)?.checked_add_years(1)?.to_string(), "1446-12-29");

    Ok(())
}
```

### Differences

`days_until`, `months_until` and `years_until` count from the date to another one, negative when the other date is earlier. Months and years are whole: a month counts once adding it doesn't pass the other date.

```rust title="src/main.rs"
use pharaonic_hijri::{Error, HijriDate};

fn main() -> Result<(), Error> {
    let start = HijriDate::new(1445, 9, 1)?;
    let eid = HijriDate::new(1445, 10, 1)?;

    assert_eq!(start.days_until(eid), 30);
    assert_eq!(start.months_until(eid), 1);
    assert_eq!(start.months_until(HijriDate::new(1445, 9, 30)?), 0);
    assert_eq!(eid.days_until(start), -30);

    // An age in Hijri years.
    let born = HijriDate::new(1410, 6, 4)?;

    assert_eq!(born.years_until(HijriDate::new(1448, 6, 3)?), 37);
    assert_eq!(born.years_until(HijriDate::new(1448, 6, 4)?), 38);

    Ok(())
}
```

### Comparing Dates

Dates compare and sort chronologically. To compare a Hijri date with a Gregorian one, convert one side first:

```rust title="src/main.rs"
use jiff::civil::date;
use pharaonic_hijri::{Error, HijriDate};

fn main() -> Result<(), Error> {
    let ramadan = HijriDate::new(1445, 9, 1)?;
    let today = HijriDate::from_gregorian(date(2024, 3, 20))?;

    assert!(today > ramadan);
    assert!(today < ramadan.checked_add_months(1)?);

    Ok(())
}
```
