## Basic Usage

`HijriDate` is a plain value: a Hijri year, month and day. Create one from a Jiff date, read its parts, do date math, format it, and turn it back into a Jiff date.

```rust title="src/main.rs"
use jiff::civil::date;
use pharaonic_hijri::{Error, HijriDate, Language};

fn main() -> Result<(), Error> {
    // Gregorian to Hijri.
    let ramadan = HijriDate::from_gregorian(date(2024, 3, 11))?;

    assert_eq!(ramadan.to_string(), "1445-09-01");
    assert_eq!((ramadan.year(), ramadan.month(), ramadan.day()), (1445, 9, 1));
    assert_eq!(ramadan.month_name(Language::English), "Ramadan");

    // Hijri date math.
    let eid = ramadan.checked_add_months(1)?;

    assert_eq!(eid.to_string(), "1445-10-01");

    // Hijri to Gregorian.
    assert_eq!(eid.to_gregorian()?, date(2024, 4, 10));

    // Formatting.
    assert_eq!(eid.strftime("%-d %B %Y", Language::Arabic)?, "1 شوّال 1445");

    Ok(())
}
```

Every conversion uses the default adjustment of one day back, the same as the PHP package. [Day Adjustment](#adjustment) explains it and how to use another one.

:::tip Copy and compare freely
`HijriDate` is `Copy`, and it implements `Eq`, `Ord` and `Hash`: compare dates with `<` and `==`, sort them, or use them as map keys.
:::
