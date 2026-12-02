# Changelog

All notable changes to this project are documented here.

## 1.0.0 - 2026-12-02

### Added

- Initial release: `HijriDate`, `Converter`, `Language` and `Error`, a port of `pharaonic/php-hijri` on `jiff` 1.x with the same conversions, including the default adjustment of one day back.
- Hijri date math (`checked_add_days`, `checked_add_months`, `checked_add_years`, `days_until`, `months_until`, `years_until`), `strftime` formatting, and Arabic and English month names.
- Optional `serde` feature: a `HijriDate` is serialized as its `YYYY-MM-DD` string.
