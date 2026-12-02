# Contributing

Thanks for contributing to this Pharaonic package.

## Branches

Each semver-compatible series has its own release line: `1.x`, `2.x`, and so on. `develop` follows the newest line. The declared `rust-version` in `Cargo.toml` is the oldest Rust the line supports; code never uses syntax or `std` APIs newer than it.

Open fixes against the oldest affected line; maintainers port them to the other lines.

## Before coding

- Target the correct supported line.
- Keep changes focused.
- Prefer the standard library and `jiff` over new abstractions or dependencies.
- Preserve public compatibility unless the change explicitly targets an approved breaking line.
- Keep conversions identical to `php-hijri`: `tests/php_parity.rs` must keep passing.

## Local quality gate

Install [`cargo-deny`](https://github.com/EmbarkStudios/cargo-deny) and run:

```bash
cargo xtask check
```

It runs formatting, Clippy (pedantic, warnings denied), the tests with default, no and all features, the docs, and `cargo deny check`. Also run the tests on the declared MSRV:

```bash
cargo +1.98 test --workspace --all-features
```

## Pull requests

Keep the PR focused and explain what changed and why. Public API additions should be deliberate and small.

Security vulnerabilities must follow `SECURITY.md`, not a public PR or issue.
