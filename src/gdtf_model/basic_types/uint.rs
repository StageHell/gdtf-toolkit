use derive_more::{Deref, Display, From, Into};
use serde::{Deserialize, Serialize};

/// An unsigned 32-bit integer parsed from an XML attribute string.
///
/// Mirrors the GDTF `Uint` primitive type.  Like [`Float`](super::Float),
/// the custom `Deserialize` implementation accepts string input (as produced
/// by `quick-xml`) in addition to native integer values.
#[derive(Debug, Clone, Copy, From, Into, Deref, Serialize, PartialEq, Eq, Hash, Display)]
pub struct Uint(pub u32);

impl<'de> Deserialize<'de> for Uint {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct UintVisitor;
        impl<'de> serde::de::Visitor<'de> for UintVisitor {
            type Value = Uint;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("an unsigned integer or string representing an unsigned integer")
            }
            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
                v.parse::<Uint>().map_err(E::custom)
            }
            fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<Self::Value, E> {
                Ok(Uint(v as u32))
            }
            fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<Self::Value, E> {
                Ok(Uint(v as u32))
            }
        }
        deserializer.deserialize_any(UintVisitor)
    }
}

impl Default for Uint {
    fn default() -> Self {
        Uint(0)
    }
}

impl std::str::FromStr for Uint {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse::<u32>()
            .map(Uint)
            .map_err(|_| "invalid Uint".to_string())
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::*;

    #[test]
    fn parse_uint() {
        let result = Uint::from_str("100");
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result, Uint(100));
    }
}
