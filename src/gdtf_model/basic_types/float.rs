use derive_more::{Deref, Display, From, Into};
use serde::{Deserialize, Serialize};

/// A 32-bit floating-point value parsed from an XML attribute string.
///
/// GDTF attributes that carry real numbers (angles, power, flux, …) are
/// represented as decimal strings such as `"300.0"` or `"87"`.  Because
/// `quick-xml` passes all attribute values as strings, using a raw `f32`
/// field would fail for values like `"300.0"` (even though `"300"` would
/// accidentally succeed).  `Float` wraps `f32` and provides a
/// `Deserialize` implementation that accepts both string and numeric inputs.
///
/// `Float` implements `Deref<Target = f32>`, `From<f32>`, and `Into<f32>`
/// so it can be used transparently wherever an `f32` is expected.
///
/// # Examples
///
/// ```
/// use gdtf_toolkit::gdtf_model::basic_types::Float;
///
/// let f: Float = "3.14".parse().unwrap();
/// assert_eq!(*f, 3.14_f32);
/// ```
#[derive(Debug, Clone, Copy, From, Into, Deref, Serialize, PartialEq, Display)]
pub struct Float(pub f32);

impl<'de> Deserialize<'de> for Float {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        struct FloatVisitor;
        impl<'de> serde::de::Visitor<'de> for FloatVisitor {
            type Value = Float;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                f.write_str("a float or string representing a float")
            }
            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
                v.parse::<Float>().map_err(E::custom)
            }
            fn visit_f32<E: serde::de::Error>(self, v: f32) -> Result<Self::Value, E> {
                Ok(Float(v))
            }
            fn visit_f64<E: serde::de::Error>(self, v: f64) -> Result<Self::Value, E> {
                Ok(Float(v as f32))
            }
            fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<Self::Value, E> {
                Ok(Float(v as f32))
            }
            fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<Self::Value, E> {
                Ok(Float(v as f32))
            }
        }
        deserializer.deserialize_any(FloatVisitor)
    }
}

impl Default for Float {
    fn default() -> Self {
        Float(0.0)
    }
}

impl std::str::FromStr for Float {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        s.parse::<f32>()
            .map(Float)
            .map_err(|_| format!("invalid float '{}'", s))
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::*;

    #[test]
    fn parse_float() {
        let result = Float::from_str("100");
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result, Float(100.0));
    }
    #[test]
    fn parse_int() {
        let result = Float::from_str("1");
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result, Float(1.0));
    }
}
