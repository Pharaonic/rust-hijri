## Hijri Calendar

The crate uses the tabular Hijri calendar, the same one as the PHP package:

- Odd months have 30 days and even months 29.
- Dhu Al-Hijjah (month 12) has 30 days in leap years, so a leap year has 355 days and a common year 354.
- Leap years are years 2, 5, 7, 10, 13, 15, 18, 21, 24, 26 and 29 of each 30-year cycle.

Each `HijriDate` answers these for its own year and month:

```rust title="src/main.rs"
use pharaonic_hijri::{Error, HijriDate};

fn main() -> Result<(), Error> {
    let date = HijriDate::new(1445, 9, 11)?;

    assert!(date.is_leap_year());
    assert_eq!(date.days_in_year(), 355);
    assert_eq!(date.days_in_month(), 30);
    assert_eq!(date.day_of_year(), 247);

    assert!(!HijriDate::new(1446, 1, 1)?.is_leap_year());

    Ok(())
}
```

### Supported Range

| Constant | Date |
| --- | --- |
| `HijriDate::MIN` | 1 Muharram 1 AH (`0001-01-01`) |
| `HijriDate::MAX` | 29 Dhu Al-Hijjah 9999 AH (`9999-12-29`) |

Conversions to Gregorian are limited by Jiff's last date, December 31, 9999, which is about 9666 AH.
