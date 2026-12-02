---
view: components.packages.package-hero
badges:
  - label: Rust Crate
    color: blue
  - label: "{package.latestVersionLabel}"
    color: green
  - label: "{package.license} License"
    color: purple
  - label: "{package.downloadsShort}+ downloads"
    color: blue
eyebrow: "{package.name}"
title: Hijri dates
highlight: for Jiff
buttons:
  - label: View Full Documentation
    href: "{card.docsUrl}"
    style: primary
    icon: arrow-right
  - label: View on GitHub
    href: "{package.githubUrl}"
    style: ghost
    external: true
install: "{card.install}"
labels:
  copy: Copy
  copied: Copied!
---

Turn any Jiff date into "1 Ramadan 1445" with `HijriDate::from_gregorian()`, do date math in Hijri months, and get the same results as the PHP Hijri package.
