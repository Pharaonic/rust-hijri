---
view: components.home.faq
badge: FAQ
title: "{package.name}"
highlight: Questions
subtitle: "Quick answers about installing and using {package.name}."
---

## What is {package.name}?

{card.description} It's a free, open-source {technology.name} crate by Pharaonic.

## How do I install {package.name}?

Run `{package.install}` in your project's root directory.

## Which Rust version does it need?

The latest release requires {package.requiresText}. It also works with Jiff 1.x dates.

## Which Cargo features does it have?

One, `serde`, off by default. It serializes a Hijri date as its `YYYY-MM-DD` string.

## Why is the Hijri date one day off from my calendar?

The crate uses the tabular Hijri calendar with a default adjustment of one day back, like the PHP package. Use a `Converter` with the adjustment that matches the calendar announced where you live.

## Does it give the same dates as the PHP Hijri package?

Yes. Both use the same calendar and the same default adjustment, and the crate's tests check thousands of dates against the PHP package.

## Is {package.name} free to use?

Yes. {package.name} is open source under the {package.license} license, so you can use it in personal and commercial projects.

## Where can I find the {package.name} documentation?

Read the [{package.name} documentation]({package.docsUrl}) for conversion, date math, formatting, and examples. The API reference is on [docs.rs](https://docs.rs/pharaonic-hijri).

## How do I report a bug or contribute to {package.name}?

Open an issue or a pull request on [GitHub]({package.githubUrl}), ask in [GitHub Discussions](https://github.com/orgs/Pharaonic/discussions), or chat with us on [Discord](https://discord.gg/XQG9RhvEvf).
