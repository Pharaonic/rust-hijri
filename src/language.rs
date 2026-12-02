/// The language of Hijri month names.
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
