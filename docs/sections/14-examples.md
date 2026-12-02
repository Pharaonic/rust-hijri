## Examples

### 1. Ramadan and Eid Dates

List when Ramadan starts and when Eid al-Fitr falls for the next few Hijri years:

```rust title="src/main.rs"
use pharaonic_hijri::{Error, HijriDate};

fn main() -> Result<(), Error> {
    let mut lines = Vec::new();

    for year in 1445..=1447 {
        let ramadan = HijriDate::new(year, 9, 1)?;
        let eid = HijriDate::new(year, 10, 1)?;

        lines.push(format!(
            "{year}: Ramadan {}, {} days, Eid {}",
            ramadan.to_gregorian()?,
            ramadan.days_in_month(),
            eid.to_gregorian()?,
        ));
    }

    assert_eq!(lines[0], "1445: Ramadan 2024-03-11, 30 days, Eid 2024-04-10");

    Ok(())
}
```

### 2. An Arabic Date Label

Show a record's date the way an Arabic interface writes it:

```rust title="src/main.rs"
use jiff::civil::date;
use pharaonic_hijri::{HijriDate, Language};

fn arabic_label(day: jiff::civil::Date) -> Result<String, pharaonic_hijri::Error> {
    HijriDate::from_gregorian(day)?.strftime("%-d %B %Y هـ", Language::Arabic)
}

fn main() -> Result<(), pharaonic_hijri::Error> {
    assert_eq!(arabic_label(date(2024, 3, 11))?, "1 رَمضان 1445 هـ");

    Ok(())
}
```

### 3. Hijri Dates in a JSON API

Return a record's `created_at` with its Hijri date, read in the user's time zone. This uses the `serde` feature.

- ===Cargo.toml

  ```toml title="Cargo.toml"
  [dependencies]
  jiff = { version = "1", features = ["serde"] }
  pharaonic-hijri = { version = "1", features = ["serde"] }
  serde = { version = "1", features = ["derive"] }
  serde_json = "1"
  ```

- ===src/main.rs

  ```rust title="src/main.rs"
  use jiff::tz::TimeZone;
  use jiff::Timestamp;
  use pharaonic_hijri::HijriDate;
  use serde::Serialize;

  #[derive(Serialize)]
  struct PostResource {
      id: u64,
      created_at: Timestamp,
      created_at_hijri: HijriDate,
  }

  fn resource(id: u64, created_at: Timestamp, tz: TimeZone) -> Result<PostResource, pharaonic_hijri::Error> {
      let created_at_hijri = HijriDate::from_gregorian(created_at.to_zoned_datetime(tz))?;

      Ok(PostResource { id, created_at, created_at_hijri })
  }

  fn main() -> Result<(), Box<dyn std::error::Error>> {
      let created_at: Timestamp = "2024-03-10T22:30:00Z".parse()?;
      let post = resource(7, created_at, TimeZone::get("Africa/Cairo")?)?;

      assert_eq!(
          serde_json::to_string(&post)?,
          r#"{"id":7,"created_at":"2024-03-10T22:30:00Z","created_at_hijri":"1445-09-01"}"#
      );

      Ok(())
  }
  ```

### 4. Age in Hijri Years

```rust title="src/main.rs"
use jiff::civil::date;
use pharaonic_hijri::{Error, HijriDate};

fn hijri_age(birthday: jiff::civil::Date, today: jiff::civil::Date) -> Result<i32, Error> {
    Ok(HijriDate::from_gregorian(birthday)?.years_until(HijriDate::from_gregorian(today)?))
}

fn main() -> Result<(), Error> {
    // 1990-01-01 is 1410-06-04, and 2026-10-07 is 1448-04-25.
    assert_eq!(hijri_age(date(1990, 1, 1), date(2026, 10, 7))?, 37);

    Ok(())
}
```

### 5. Validating User Input

Read a Hijri date from a form and turn every failure into a message:

```rust title="src/main.rs"
use pharaonic_hijri::{Error, HijriDate};

fn validate(input: &str) -> Result<jiff::civil::Date, String> {
    let date: HijriDate = input.parse().map_err(|error: Error| match error {
        Error::Parse => "Write the date as YYYY-MM-DD.".to_owned(),
        Error::InvalidDate => "That day doesn't exist in the Hijri calendar.".to_owned(),
        other => other.to_string(),
    })?;

    date.to_gregorian().map_err(|error| error.to_string())
}

fn main() {
    assert_eq!(validate("1445-09-01"), Ok(jiff::civil::date(2024, 3, 11)));
    assert_eq!(validate("1445-02-30"), Err("That day doesn't exist in the Hijri calendar.".to_owned()));
}
```
