:::badges
- Rust Crate {color=blue}
- {release.label} {color=green}
- {package.license} License {color=purple}
:::

# Hijri

Hijri (Islamic) calendar dates for Rust, built on [Jiff](https://docs.rs/jiff). Convert any Jiff date to Hijri and back, add days, months and years in the Hijri calendar, format dates with Arabic or English month names, and parse Hijri strings. It is the Rust port of the PHP Hijri package: the same Gregorian date gives the same Hijri date in both.

:::features
### Gregorian to Hijri {icon="arrow-long-right"}
Convert a Jiff Date, DateTime or ZonedDateTime with one call.

### Hijri to Gregorian {icon="switch"}
Get a Jiff civil date back from any Hijri date.

### Hijri Date Math {icon="clock"}
Add days, months and years, and count the whole months and years between two dates.

### Formatting {icon="document"}
Format with strftime-style directives such as day, month name and year.

### Arabic and English Months {icon="translate"}
Every month name in Arabic, or transliterated into English.

### Same Results as PHP Hijri {icon="check-circle"}
The same tabular calendar and the same default adjustment, checked against the PHP package.
:::

:::info Quick Tip
A Jiff Timestamp, such as a database created_at, is an instant without a date. Read it in a time zone first, `created_at.to_zoned_datetime(tz)`, then convert it: the same instant can be a different day in Cairo and in UTC.
:::
