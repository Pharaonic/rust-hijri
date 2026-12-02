use std::str::FromStr;

use crate::Error;

/// The language of Hijri month names.
///
/// A language also parses from its code or its English name, such as a
/// setting read from the environment: see [`Language::from_str`].
///
/// # Example
///
/// ```
/// use pharaonic_hijri::{HijriDate, Language};
///
/// let date = HijriDate::new(1445, 9, 1)?;
///
/// assert_eq!(date.month_name(Language::Arabic), "رَمضان");
/// assert_eq!(date.month_name(Language::English), "Ramadan");
/// assert_eq!("ar".parse::<Language>()?, Language::Arabic);
/// # Ok::<(), pharaonic_hijri::Error>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Language {
    /// Arabic names, such as `رَمضان`.
    Arabic,
    /// English transliterations, such as `Ramadan`.
    English,
}

const ARABIC_MONTHS: [&str; 12] = [
    "مُحرَّم",
    "صفَر",
    "ربيع الأول",
    "ربيع الآخر",
    "جمادى الأول",
    "جمادى الآخرة",
    "رَجب",
    "شَعبان",
    "رَمضان",
    "شوّال",
    "ذو القِعدة",
    "ذو الحِجّة",
];

const ENGLISH_MONTHS: [&str; 12] = [
    "Muharram",
    "Safar",
    "Rabi' Al-Awwal",
    "Rabi' Al-Akher",
    "Jumada Al-Awwal",
    "Jumada Al-Akherah",
    "Rajab",
    "Sha'aban",
    "Ramadan",
    "Shawwal",
    "Dhu Al-Qi'dah",
    "Dhu Al-Hijjah",
];

impl FromStr for Language {
    type Err = Error;

    /// Parses a language from its code (`ar`, `en`) or its English name
    /// (`arabic`, `english`), ignoring case and surrounding whitespace.
    ///
    /// # Errors
    ///
    /// Returns [`Error::UnknownLanguage`] for any other text.
    ///
    /// # Example
    ///
    /// ```
    /// use pharaonic_hijri::{Error, Language};
    ///
    /// assert_eq!("en".parse::<Language>(), Ok(Language::English));
    /// assert_eq!(" Arabic ".parse::<Language>(), Ok(Language::Arabic));
    /// assert_eq!("fr".parse::<Language>(), Err(Error::UnknownLanguage));
    /// ```
    fn from_str(text: &str) -> Result<Self, Error> {
        let text = text.trim();

        if text.eq_ignore_ascii_case("ar") || text.eq_ignore_ascii_case("arabic") {
            Ok(Self::Arabic)
        } else if text.eq_ignore_ascii_case("en") || text.eq_ignore_ascii_case("english") {
            Ok(Self::English)
        } else {
            Err(Error::UnknownLanguage)
        }
    }
}

impl Language {
    /// Returns the name of a valid month (1 to 12).
    pub(crate) fn month_name(self, month: i8) -> &'static str {
        let index = usize::try_from(month - 1).expect("a HijriDate month is 1 to 12");

        match self {
            Self::Arabic => ARABIC_MONTHS[index],
            Self::English => ENGLISH_MONTHS[index],
        }
    }
}
