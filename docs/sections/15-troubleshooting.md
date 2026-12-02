## Troubleshooting

### The Hijri date is one day off

The tabular calendar can differ from the calendar announced where you live by a day or two, and the default adjustment is `-1`. Use a `Converter` with the adjustment that matches your calendar, such as `Converter::new(0)`. See [Day Adjustment](#adjustment).

### A record's date is a day off for some users

A `Timestamp` was read in the wrong time zone. Convert it in the user's time zone, not UTC: `HijriDate::from_gregorian(created_at.to_zoned_datetime(tz))`. See [Timestamps and created_at](#gregorian-to-hijri).

### `the trait bound Date: From<Timestamp> is not satisfied`

`from_gregorian` doesn't take a `Timestamp`, because an instant has no date of its own. Choose a time zone first with `to_zoned_datetime(tz)`.

### `HijriDate: Serialize is not satisfied`

The `serde` feature is off by default. Enable it: `pharaonic-hijri = { version = "1", features = ["serde"] }`.

### `strftime` returns `Error::UnknownDirective`

Only the [listed directives](#formatting) are supported. Weekdays (`%A`) and times (`%H`, `%M`) belong to the Gregorian date: format them with Jiff. A trailing or unknown `%` needs `%%`.

### `Error::OutOfRange` from a conversion

The date is outside what both calendars can hold: before July 19, 622, after 9999 AH, or a Hijri date whose Gregorian day is after December 31, 9999.
