use std::fmt::Write;

use crate::{Error, HijriDate, Language};

/// Formats a date with the directives documented on
/// [`HijriDate::strftime`].
pub(crate) fn format(date: HijriDate, format: &str, language: Language) -> Result<String, Error> {
    let mut output = String::with_capacity(format.len() + 16);
    let mut chars = format.chars();

    while let Some(char) = chars.next() {
        if char != '%' {
            output.push(char);
            continue;
        }

        let directive = match chars.next() {
            Some('-') => match chars.next() {
                Some('m') => "-m",
                Some('d') => "-d",
                _ => return Err(Error::UnknownDirective),
            },
            Some('Y') => "Y",
            Some('y') => "y",
            Some('m') => "m",
            Some('d') => "d",
            Some('e') => "e",
            Some('j') => "j",
            Some('B') => "B",
            Some('%') => "%",
            _ => return Err(Error::UnknownDirective),
        };

        // Writing to a String never fails.
        let _ = match directive {
            "Y" => write!(output, "{:04}", date.year()),
            "y" => write!(output, "{:02}", date.year() % 100),
            "m" => write!(output, "{:02}", date.month()),
            "-m" => write!(output, "{}", date.month()),
            "d" => write!(output, "{:02}", date.day()),
            "-d" => write!(output, "{}", date.day()),
            "e" => write!(output, "{:>2}", date.day()),
            "j" => write!(output, "{:03}", date.day_of_year()),
            "B" => output.write_str(date.month_name(language)),
            _ => output.write_char('%'),
        };
    }

    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(year: i16, month: i8, day: i8) -> HijriDate {
        HijriDate::new(year, month, day).unwrap()
    }

    #[test]
    fn every_directive() {
        let formatted = format(
            date(1405, 2, 3),
            "%Y|%y|%m|%-m|%d|%-d|%e|%j|%B|%%",
            Language::English,
        );

        assert_eq!(formatted.unwrap(), "1405|05|02|2|03|3| 3|033|Safar|%");
    }

    #[test]
    fn small_years_are_padded() {
        assert_eq!(
            format(date(7, 1, 1), "%Y %y", Language::English).unwrap(),
            "0007 07"
        );
    }

    #[test]
    fn text_is_kept_as_it_is() {
        assert_eq!(
            format(date(1445, 9, 1), "يوم %-d من %B", Language::Arabic).unwrap(),
            "يوم 1 من رَمضان"
        );
        assert_eq!(format(date(1445, 9, 1), "", Language::English).unwrap(), "");
    }

    #[test]
    fn unknown_directives_fail() {
        for pattern in ["%A", "%H", "%b", "%-y", "%-", "%", "100%"] {
            assert_eq!(
                format(date(1445, 9, 1), pattern, Language::English),
                Err(Error::UnknownDirective),
                "{pattern}"
            );
        }
    }
}
