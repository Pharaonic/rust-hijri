## Errors

Every fallible method returns `Result<_, pharaonic_hijri::Error>`. The crate never panics on your input. `Error` implements `std::error::Error`, so `?` turns it into `Box<dyn Error>`, `anyhow::Error` and similar types.

| Variant | When | Message |
| --- | --- | --- |
| `Error::InvalidDate` | The month or the day doesn't exist (`1445-02-30`, month 13) | `invalid hijri date` |
| `Error::OutOfRange` | A year outside 1 to 9999, a Gregorian date before July 622 or after the end of Jiff's dates, or math that leaves that range | `date is outside the supported range` |
| `Error::Parse` | A string that isn't `YYYY-MM-DD` | `hijri date must use the YYYY-MM-DD format` |
| `Error::UnknownDirective` | A `strftime` directive the crate doesn't support, or a `%` at the end | `unsupported strftime directive` |
| `Error::UnknownLanguage` | Text that isn't `ar`, `en`, `arabic` or `english` when parsing a `Language` | `unknown language, expected ar or en` |

`Error` is `#[non_exhaustive]`, so a `match` needs a wildcard arm:

```rust title="src/main.rs"
use pharaonic_hijri::{Error, HijriDate};

fn describe(input: &str) -> String {
    match input.parse::<HijriDate>() {
        Ok(date) => format!("valid: {date}"),
        Err(Error::Parse) => "use the YYYY-MM-DD format".to_owned(),
        Err(Error::InvalidDate) => "that day doesn't exist".to_owned(),
        Err(error) => error.to_string(),
    }
}

fn main() {
    assert_eq!(describe("1445-9-1"), "valid: 1445-09-01");
    assert_eq!(describe("01/09/1445"), "use the YYYY-MM-DD format");
    assert_eq!(describe("1445-02-30"), "that day doesn't exist");
    assert_eq!(describe("0-01-01"), "date is outside the supported range");
}
```
