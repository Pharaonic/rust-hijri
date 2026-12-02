//! `serde` support: a [`HijriDate`] is serialized as its `YYYY-MM-DD` string.

use std::fmt;

use serde_core::de::{self, Visitor};
use serde_core::{Deserialize, Deserializer, Serialize, Serializer};

use crate::HijriDate;

impl Serialize for HijriDate {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for HijriDate {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_str(HijriDateVisitor)
    }
}

struct HijriDateVisitor;

impl Visitor<'_> for HijriDateVisitor {
    type Value = HijriDate;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a Hijri date in the YYYY-MM-DD format")
    }

    fn visit_str<E: de::Error>(self, value: &str) -> Result<HijriDate, E> {
        value.parse().map_err(E::custom)
    }
}
