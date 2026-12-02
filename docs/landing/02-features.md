---
view: components.packages.features
variant: compact
badge: Key Features
title: Everything you need to work with Hijri dates
subtitle: One small value type, no global state, and no panics on your input.
items:
  - icon: arrow-long-right
    title: Gregorian to Hijri
    text: Pass a Jiff `Date`, `DateTime` or `ZonedDateTime` to `HijriDate::from_gregorian()`.
  - icon: switch
    title: Hijri to Gregorian
    text: "`to_gregorian()` returns a Jiff `civil::Date`, ready for times and time zones."
  - icon: clock
    title: Hijri Date Math
    text: "`checked_add_months()`, `days_until()` and `years_until()` follow Hijri months and years."
  - icon: document
    title: strftime Formatting
    text: Format with `%d`, `%B`, `%Y` and friends, and parse `YYYY-MM-DD` strings.
  - icon: translate
    title: Arabic and English Months
    text: Every month name in Arabic, or transliterated into English.
  - icon: plus-circle
    title: Day Adjustment
    text: Match your local calendar with a `Converter` that shifts conversions by whole days.
---
