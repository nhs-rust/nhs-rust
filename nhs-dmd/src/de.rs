//! Serde helpers for dm+d conventions.
//!
//! They read the XML files, and also the JSON that the types write.

use crate::{Code, Date, Decimal};
use serde::de::{Deserializer, Error, Unexpected, Visitor};
use std::fmt;
use std::marker::PhantomData;

/// A flag that is either absent, or present and set to 1.
pub(crate) fn flag<'de, D: Deserializer<'de>>(d: D) -> Result<bool, D::Error> {
    struct Flag;

    impl Visitor<'_> for Flag {
        type Value = bool;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str("a flag, 0 or 1")
        }

        fn visit_bool<E: Error>(self, value: bool) -> Result<bool, E> {
            Ok(value)
        }

        fn visit_str<E: Error>(self, text: &str) -> Result<bool, E> {
            // quick-xml itself turns "1" and "0" into booleans.
            if text.trim().is_empty() {
                Ok(false)
            } else {
                Err(E::invalid_value(Unexpected::Str(text), &self))
            }
        }
    }

    d.deserialize_bool(Flag)
}

/// The type of an optional field.
pub(crate) trait Field: Sized {
    /// True if JSON holds this type as a number, not a string.
    const IS_NUMBER: bool = false;
    const IS_TEXT: bool = false;

    fn from_text(text: &str) -> Option<Self>;
}

/// Absent fields, nulls and blank XML elements are absent. JSON strings are literal.
pub(crate) fn optional<'de, D: Deserializer<'de>, T: Field>(d: D) -> Result<Option<T>, D::Error> {
    struct Optional<T>(PhantomData<T>);

    impl<'de, T: Field> Visitor<'de> for Optional<T> {
        type Value = Option<T>;

        fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(f, "an optional {}", std::any::type_name::<T>())
        }

        fn visit_none<E: Error>(self) -> Result<Self::Value, E> {
            Ok(None)
        }

        fn visit_some<D: Deserializer<'de>>(self, d: D) -> Result<Self::Value, D::Error> {
            if T::IS_NUMBER {
                d.deserialize_u64(self)
            } else if T::IS_TEXT {
                // quick-xml presents elements as maps, JSON presents strings directly.
                d.deserialize_any(self)
            } else {
                d.deserialize_str(self)
            }
        }

        fn visit_u64<E: Error>(self, n: u64) -> Result<Self::Value, E> {
            if !T::IS_NUMBER {
                return Err(E::invalid_type(Unexpected::Unsigned(n), &self));
            }
            T::from_text(&n.to_string())
                .map(Some)
                .ok_or_else(|| E::invalid_value(Unexpected::Unsigned(n), &self))
        }

        fn visit_map<M: serde::de::MapAccess<'de>>(self, map: M) -> Result<Self::Value, M::Error> {
            use serde::Deserialize;
            #[derive(Deserialize)]
            #[serde(deny_unknown_fields)]
            struct Element {
                #[serde(rename = "$text", default)]
                text: String,
            }
            let element = Element::deserialize(serde::de::value::MapAccessDeserializer::new(map))?;
            if element.text.trim().is_empty() {
                return Ok(None);
            }
            self.visit_str(&element.text)
        }

        fn visit_str<E: Error>(self, text: &str) -> Result<Self::Value, E> {
            if !T::IS_TEXT && text.trim().is_empty() {
                return Ok(None);
            }
            T::from_text(text)
                .map(Some)
                .ok_or_else(|| E::invalid_value(Unexpected::Str(text), &self))
        }
    }

    d.deserialize_option(Optional(PhantomData))
}

macro_rules! number_field {
    ($($type:ty),*) => {$(
        impl Field for $type {
            const IS_NUMBER: bool = true;

            fn from_text(text: &str) -> Option<Self> {
                text.trim().parse().ok()
            }
        }
    )*};
}
number_field!(u8, u64);
number_field!(
    crate::VtmId,
    crate::VmpId,
    crate::IngredientId,
    crate::UnitOfMeasureId,
    crate::TradeFamilyId,
    crate::TradeFamilyGroupId
);

impl Field for String {
    const IS_TEXT: bool = true;

    fn from_text(text: &str) -> Option<Self> {
        Some(text.to_owned())
    }
}

impl Field for Code {
    const IS_TEXT: bool = true;

    fn from_text(text: &str) -> Option<Self> {
        Some(text.into())
    }
}

impl Field for Date {
    fn from_text(text: &str) -> Option<Self> {
        text.trim().parse().ok()
    }
}

impl Field for Decimal {
    fn from_text(text: &str) -> Option<Self> {
        // `from_str` would round a value with too many digits.
        Decimal::from_str_exact(text.trim()).ok()
    }
}
