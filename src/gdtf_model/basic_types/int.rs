use derive_more::{Deref, Display, From, Into};
use serde::{Deserialize, Serialize};

/// A signed 32-bit integer parsed from an XML attribute string.
///
/// Mirrors the GDTF `Integer` primitive type.  Like [`Float`](super::Float),
/// the custom `Deserialize` implementation accepts string input (as produced
/// by `quick-xml`) in addition to native integer values.
#[derive(Debug, Clone, Copy, From, Into, Deref, Serialize, PartialEq, Eq, Hash, Display)]
pub struct Int(pub i32);

impl<'de> Deserialize<'de> for Int {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct IntVisitor;
        impl<'de> serde::de::Visitor<'de> for IntVisitor {
            type Value = Int;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("an integer or string representing an integer")
            }
            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
                v.parse::<Int>().map_err(E::custom)
            }
            fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<Self::Value, E> {
                Ok(Int(v as i32))
            }
            fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<Self::Value, E> {
                Ok(Int(v as i32))
            }
        }
        deserializer.deserialize_any(IntVisitor)
    }
}

impl Default for Int {
    fn default() -> Self {
        Int(0)
    }
}

impl std::str::FromStr for Int {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse::<i32>()
            .map(Int)
            .map_err(|_| "invalid Int".to_string())
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::*;

    #[test]
    fn parse_int() {
        let result = Int::from_str("100");
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result, Int(100));
    }

    #[test]
    fn parse_negative_int() {
        let result = Int::from_str("-100");
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result, Int(-100));
    }
}
