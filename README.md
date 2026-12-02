<p align="center"><a href="https://pharaonic.dev/packages/rust/hijri" target="_blank"><img src="https://raw.githubusercontent.com/Pharaonic/rust-hijri/develop/docs/cover.webp"></a></p>

<p align="center">
  <a href="https://www.rust-lang.org" target="_blank"><img src="https://img.shields.io/static/v1?label=Rust&message=1.98%2B&color=orange&style=flat-square" alt="Rust Version : 1.98+"></a>
  <img src="https://img.shields.io/static/v1?label=License&message=MIT&color=brightgreen&style=flat-square" alt="License">
  <img src="https://github.com/Pharaonic/rust-hijri/actions/workflows/build.yml/badge.svg?branch=develop" alt="Build">
  <br>
  <a href="https://crates.io/crates/pharaonic-hijri" target="_blank"><img src="https://img.shields.io/crates/v/pharaonic-hijri?style=flat-square" alt="Crates.io Version"></a>
  <a href="https://crates.io/crates/pharaonic-hijri" target="_blank"><img src="https://img.shields.io/crates/d/pharaonic-hijri?style=flat-square" alt="Crates.io Downloads"></a>
  <a href="https://docs.rs/pharaonic-hijri" target="_blank"><img src="https://img.shields.io/docsrs/pharaonic-hijri?style=flat-square" alt="docs.rs"></a>
</p>

<h3 align="center">Hijri (Islamic) calendar dates for Jiff: conversion, calendar math, formatting and Arabic/English month names.</h3>
<br>

## Installation

```bash
cargo add pharaonic-hijri jiff
```

## Usage

```rust
use jiff::civil::date;
use pharaonic_hijri::{Error, HijriDate, Language};

fn main() -> Result<(), Error> {
    let ramadan = HijriDate::from_gregorian(date(2024, 3, 11))?;

    assert_eq!(ramadan.to_string(), "1445-09-01");
    assert_eq!(ramadan.strftime("%-d %B %Y", Language::Arabic)?, "1 رَمضان 1445");
    assert_eq!(ramadan.checked_add_months(1)?.to_gregorian()?, date(2024, 4, 10));

    Ok(())
}
```

A `jiff::Timestamp`, such as a database `created_at`, needs a time zone first: `HijriDate::from_gregorian(created_at.to_zoned_datetime(tz))`.

## Documentation

Full documentation: [Hijri Documentation](https://pharaonic.dev/packages/rust/hijri), and the API reference on [docs.rs](https://docs.rs/pharaonic-hijri).

## Support & Security

See [SUPPORT.md](SUPPORT.md) and [SECURITY.md](SECURITY.md). Contributions are welcome; see [CONTRIBUTING.md](CONTRIBUTING.md).

## License

MIT. See [LICENSE](LICENSE).
