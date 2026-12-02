## Installation

Add the crate to your project with Cargo.

### Requirements

- Rust 1.98 or newer (the crate's `rust-version`)
- [Jiff](https://docs.rs/jiff) 1.x, whose dates the crate converts

### Cargo Installation

```bash title="Terminal" no-line-numbers
cargo add pharaonic-hijri jiff
```

Or add the dependencies to `Cargo.toml` yourself:

```toml title="Cargo.toml"
[dependencies]
jiff = "1"
pharaonic-hijri = "1"
```

### Optional Features

The crate has one optional feature, `serde`, which serializes a `HijriDate` as its `YYYY-MM-DD` string. It is off by default:

```bash title="Terminal" no-line-numbers
cargo add pharaonic-hijri --features serde
```

See [Cargo Features](#features) for details.

:::success Installation Complete
You're all set! There is nothing to configure: import `HijriDate` from `pharaonic_hijri` and start converting dates.
:::
