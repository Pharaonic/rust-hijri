---
view: components.packages.quick-look
title: A quick look
subtitle: Convert a date, move a month ahead, and format it in Arabic.
file: src/main.rs
language: rust
code: |
  use jiff::civil::date;
  use pharaonic_hijri::{HijriDate, Language};

  let ramadan = HijriDate::from_gregorian(date(2024, 3, 11))?;
  ramadan.to_string(); // "1445-09-01"

  let eid = ramadan.checked_add_months(1)?;
  eid.to_gregorian()?; // 2024-04-10
  eid.strftime("%-d %B %Y", Language::Arabic)?; // "1 شوّال 1445"
---
