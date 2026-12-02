## Coming from PHP Hijri

The crate is the Rust port of the PHP Hijri package. The conversions match, including the default adjustment of `-1`, so a date stored by a PHP app reads the same in a Rust one.

| PHP Hijri | Rust |
| --- | --- |
| `Carbon::parse('2024-03-11')->toHijri()` | `HijriDate::from_gregorian(date(2024, 3, 11))?` |
| `Carbon::fromHijri(1445, 9, 1)` | `HijriDate::new(1445, 9, 1)?.to_gregorian()?` |
| `Carbon::parseHijri('1445-09-01')` | `"1445-09-01".parse::<HijriDate>()?.to_gregorian()?` |
| `$hijri->toGregorian()` | `hijri.to_gregorian()?` |
| `$hijri->year`, `->month`, `->day` | `hijri.year()`, `.month()`, `.day()` |
| `$hijri->addDays(1)` | `hijri.checked_add_days(1)?` |
| `$hijri->addMonthsNoOverflow(1)` | `hijri.checked_add_months(1)?` |
| `$hijri->diffInMonths($other)` | `hijri.months_until(other)` |
| `$hijri->isLeapYear()` | `hijri.is_leap_year()` |
| `$hijri->format('j F Y')` | `hijri.strftime("%-d %B %Y", Language::English)?` |
| `Hijri::setHijriAdjustment(0)` (global) | `Converter::new(0)` (a value you pass) |

### Deliberate Differences

- **No global adjustment.** A `Converter` carries any adjustment other than the default.
- **Months don't overflow.** `checked_add_months` keeps the day or uses the month's last day, like `addMonthsNoOverflow()`. Carbon's default `addMonth()` overflows into the next month instead.
- **Dates only.** A `HijriDate` has no time or time zone. Parsing doesn't accept the `HH:MM[:SS]` part that `parseHijri()` reads: add the time to the Gregorian date with Jiff.
- **strftime, not PHP format characters.** `%j` counts from 1 where PHP's `z` counts from 0, and weekday names come from the Gregorian date through Jiff.
- **Language is an argument.** Month names follow the `Language` you pass, not a locale.
