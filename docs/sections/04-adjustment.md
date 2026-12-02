## Day Adjustment

The crate uses the tabular Hijri calendar: a fixed rule for month lengths and leap years. The calendar announced in your country, from moon sighting or from a published calendar such as Umm al-Qura, can differ from it by a day or two. The adjustment moves the Gregorian date by a number of days before it is read as a Hijri date, and back again the other way.

The default is `-1` (`Converter::DEFAULT_ADJUSTMENT`), the same as the PHP package. `HijriDate::from_gregorian` and `HijriDate::to_gregorian` always use it.

### Another Adjustment

Use a `Converter` for any other number of days:

```rust title="src/main.rs"
use jiff::civil::date;
use pharaonic_hijri::{Converter, Error, HijriDate};

fn main() -> Result<(), Error> {
    let today = date(2024, 3, 11);

    assert_eq!(HijriDate::from_gregorian(today)?.to_string(), "1445-09-01"); // -1
    assert_eq!(Converter::new(0).to_hijri(today)?.to_string(), "1445-09-02");
    assert_eq!(Converter::new(1).to_hijri(today)?.to_string(), "1445-09-03");

    // The same converter turns its Hijri dates back into the same Gregorian ones.
    let converter = Converter::new(0);
    let hijri = converter.to_hijri(today)?;

    assert_eq!(converter.to_gregorian(hijri)?, today);

    Ok(())
}
```

### Keeping One Adjustment for Your App

There is no global setting. A `Converter` is a small `Copy` value, so build it once from your configuration and pass it where you convert dates:

```rust title="src/main.rs"
use jiff::civil::date;
use pharaonic_hijri::{Converter, Error, HijriDate};

struct Settings {
    hijri: Converter,
}

fn ramadan_start(settings: &Settings, year: i16) -> Result<jiff::civil::Date, Error> {
    settings.hijri.to_gregorian(HijriDate::new(year, 9, 1)?)
}

fn main() -> Result<(), Error> {
    let settings = Settings { hijri: Converter::new(0) };

    assert_eq!(ramadan_start(&settings, 1445)?, date(2024, 3, 10));

    Ok(())
}
```

:::info Why the default is -1
The PHP package has used one day back since its first release, so the Rust crate keeps it: both libraries give the same Hijri date for the same day. Pass `Converter::new(0)` for the plain tabular calendar.
:::
