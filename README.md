<p align="center"><a href="https://pharaonic.dev/packages/rust/hijri" target="_blank"><img src="https://raw.githubusercontent.com/Pharaonic/rust-hijri/develop/docs/cover.webp"></a></p>

<p align="center">
  <a href="https://www.rust-lang.org" target="_blank"><img src="https://img.shields.io/static/v1?label=Rust&message=1.98%2B&color=DEA584&style=flat-square" alt="Rust Version : 1.98+"></a>
  <img src="https://img.shields.io/static/v1?label=License&message=MIT&color=brightgreen&style=flat-square" alt="License">
  <img src="https://github.com/Pharaonic/rust-hijri/actions/workflows/build.yml/badge.svg?branch=develop" alt="Build">
  <br>
  <a href="https://crates.io/crates/pharaonic-hijri" target="_blank"><img src="https://img.shields.io/static/v1?label=crates.io&message=pharaonic-hijri&color=DEA584&logo=rust&logoColor=white&style=flat-square" alt="Source"></a>
  <a href="https://crates.io/crates/pharaonic-hijri" target="_blank"><img src="https://img.shields.io/crates/v/pharaonic-hijri?style=flat-square" alt="Crates.io Version"></a>
  <a href="https://crates.io/crates/pharaonic-hijri" target="_blank"><img src="https://img.shields.io/crates/d/pharaonic-hijri?style=flat-square" alt="Crates.io Downloads"></a>
  <a href="https://docs.rs/pharaonic-hijri" target="_blank"><img src="https://img.shields.io/docsrs/pharaonic-hijri?style=flat-square" alt="docs.rs"></a>
</p>

<h3 align="center">Hijri (Islamic) dates for Rust, powered by Jiff.</h3>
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
    let hijri = HijriDate::from_gregorian(date(2024, 3, 11))?;

    println!("{hijri}");                                            // 1445-09-01
    println!("{}", hijri.strftime("%-d %B %Y", Language::English)?); // 1 Ramadan 1445
    println!("{}", HijriDate::new(1445, 10, 1)?.to_gregorian()?);    // 2024-04-10

    Ok(())
}
```

## Documentation

Full documentation: [Hijri Documentation](https://pharaonic.dev/packages/rust/hijri), and the API reference on [docs.rs](https://docs.rs/pharaonic-hijri).

## Support & Security

See [SUPPORT.md](SUPPORT.md) and [SECURITY.md](SECURITY.md). Contributions are welcome; see [CONTRIBUTING.md](CONTRIBUTING.md).

## License

MIT. See [LICENSE](LICENSE).
