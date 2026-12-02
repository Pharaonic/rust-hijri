## Formatting

### Display

A `HijriDate` prints as `YYYY-MM-DD`, with the year padded to four digits. Parsing that string gives the same date back.

```rust title="src/main.rs"
use pharaonic_hijri::{Error, HijriDate};

fn main() -> Result<(), Error> {
    let date = HijriDate::new(1445, 9, 1)?;

    assert_eq!(date.to_string(), "1445-09-01");
    assert_eq!(format!("Ramadan starts on {date}"), "Ramadan starts on 1445-09-01");
    assert_eq!(date.to_string().parse::<HijriDate>()?, date);

    Ok(())
}
```

### strftime

`strftime` formats with these directives. The month name follows the `Language` you pass.

| Directive | Output | Example |
| --- | --- | --- |
| `%Y` | Year, at least four digits | `1445` |
| `%y` | Last two digits of the year | `45` |
| `%m` | Month, two digits | `09` |
| `%-m` | Month, no padding | `9` |
| `%d` | Day, two digits | `05` |
| `%-d` | Day, no padding | `5` |
| `%e` | Day, padded with a space | ` 5` |
| `%j` | Day of the year, three digits | `241` |
| `%B` | Month name | `Ramadan`, `رَمضان` |
| `%%` | A literal `%` | `%` |

```rust title="src/main.rs"
use pharaonic_hijri::{Error, HijriDate, Language};

fn main() -> Result<(), Error> {
    let date = HijriDate::new(1445, 9, 5)?;

    assert_eq!(date.strftime("%-d %B %Y", Language::English)?, "5 Ramadan 1445");
    assert_eq!(date.strftime("%d %B %Y هـ", Language::Arabic)?, "05 رَمضان 1445 هـ");
    assert_eq!(date.strftime("%Y/%m/%d", Language::English)?, "1445/09/05");

    // Any other directive is an error, never silently dropped.
    assert_eq!(date.strftime("%A", Language::English), Err(Error::UnknownDirective));

    Ok(())
}
```

### Weekdays and Times

The weekday and the time belong to the Gregorian date, so format them with Jiff and join the two:

```rust title="src/main.rs"
use jiff::civil::date;
use pharaonic_hijri::{HijriDate, Language};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let day = date(2024, 3, 11);
    let hijri = HijriDate::from_gregorian(day)?;

    let label = format!("{}, {}", day.strftime("%A"), hijri.strftime("%-d %B %Y", Language::English)?);

    assert_eq!(label, "Monday, 1 Ramadan 1445");

    Ok(())
}
```

### Month Names

`month_name` returns the month's name in a `Language`:

| Month | Arabic | English |
| --- | --- | --- |
| 1 | مُحرَّم | Muharram |
| 2 | صفَر | Safar |
| 3 | ربيع الأول | Rabi' Al-Awwal |
| 4 | ربيع الآخر | Rabi' Al-Akher |
| 5 | جمادى الأول | Jumada Al-Awwal |
| 6 | جمادى الآخرة | Jumada Al-Akherah |
| 7 | رَجب | Rajab |
| 8 | شَعبان | Sha'aban |
| 9 | رَمضان | Ramadan |
| 10 | شوّال | Shawwal |
| 11 | ذو القِعدة | Dhu Al-Qi'dah |
| 12 | ذو الحِجّة | Dhu Al-Hijjah |

```rust title="src/main.rs"
use pharaonic_hijri::{Error, HijriDate, Language};

fn main() -> Result<(), Error> {
    let date = HijriDate::new(1445, 12, 10)?;

    assert_eq!(date.month_name(Language::Arabic), "ذو الحِجّة");
    assert_eq!(date.month_name(Language::English), "Dhu Al-Hijjah");

    Ok(())
}
```

To take the language from a setting, parse it. Codes and English names work, in any case:

```rust title="src/main.rs"
use pharaonic_hijri::{Error, HijriDate, Language};

fn main() -> Result<(), Error> {
    let language: Language = std::env::var("HIJRI_LANGUAGE")
        .as_deref()
        .unwrap_or("en")
        .parse()?;

    let date = HijriDate::new(1445, 9, 1)?;

    println!("{}", date.strftime("%-d %B %Y", language)?);

    Ok(())
}
```
