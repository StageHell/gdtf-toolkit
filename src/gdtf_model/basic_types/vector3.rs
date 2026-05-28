use std::str::FromStr;

use derive_more::Display;
use serde::{Deserialize, Serialize};

use crate::gdtf_model::basic_types::Float;

/// A 3D vector parsed from a `"{x,y,z}"` XML attribute string.
#[derive(Debug, Clone, Copy, PartialEq, Display)]
#[display("{{{},{},{}}}", x, y, z)]
pub struct Vector3 {
    /// X component.
    pub x: Float,
    /// Y component.
    pub y: Float,
    /// Z component.
    pub z: Float,
}

impl Vector3 {
    /// Creates a new `Vector3` from its components.
    pub fn new(x: Float, y: Float, z: Float) -> Self {
        Vector3 { x, y, z }
    }
}

impl FromStr for Vector3 {
    type Err = String;

    /// Parses a `"{x,y,z}"` string (e.g. `"{1.0,2.0,3.0}"`).
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let trimmed = s.trim();
        let inner = trimmed
            .strip_prefix('{')
            .and_then(|s| s.strip_suffix('}'))
            .ok_or_else(|| format!("expected '{{x,y,z}}' format, got '{s}'"))?;
        let parts: Vec<&str> = inner.splitn(3, ',').collect();
        if parts.len() != 3 {
            return Err(format!("expected 3 components, got {}", parts.len()));
        }
        let x = parts[0]
            .trim()
            .parse::<Float>()
            .map_err(|e| format!("invalid x: {e}"))?;
        let y = parts[1]
            .trim()
            .parse::<Float>()
            .map_err(|e| format!("invalid y: {e}"))?;
        let z = parts[2]
            .trim()
            .parse::<Float>()
            .map_err(|e| format!("invalid z: {e}"))?;
        Ok(Vector3 { x, y, z })
    }
}

impl Default for Vector3 {
    fn default() -> Self {
        Vector3 {
            x: Float(0.0),
            y: Float(0.0),
            z: Float(0.0),
        }
    }
}

impl<'de> Deserialize<'de> for Vector3 {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s: String = Deserialize::deserialize(deserializer)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}

impl Serialize for Vector3 {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&format!("{{{},{},{}}}", self.x, self.y, self.z))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_vector3() {
        let v = Vector3::from_str("{1.0,2.0,3.0}").unwrap();
        assert_eq!(v.x, Float(1.0));
        assert_eq!(v.y, Float(2.0));
        assert_eq!(v.z, Float(3.0));
    }

    #[test]
    fn parses_vector3_no_fractional() {
        let v = Vector3::from_str("{1,2,3}").unwrap();
        assert_eq!(v.x, Float(1.0));
        assert_eq!(v.y, Float(2.0));
        assert_eq!(v.z, Float(3.0));
    }

    #[test]
    fn rejects_missing_braces() {
        assert!(Vector3::from_str("1,2,3").is_err());
    }

    #[test]
    fn rejects_wrong_count() {
        assert!(Vector3::from_str("{1,2}").is_err());
    }

    #[test]
    fn roundtrip() {
        use quick_xml::{de::from_str, se::to_string};

        #[derive(Debug, PartialEq, Serialize, Deserialize)]
        struct Wrapper {
            #[serde(rename = "@V")]
            v: Vector3,
        }

        let xml = r#"<Wrapper V="{0.500000,1.000000,2.000000}"/>"#;
        let w: Wrapper = from_str(xml).expect("parse failed");
        assert_eq!(w.v.x, Float(0.5));
        assert_eq!(w.v.z, Float(2.0));

        let xml2 = to_string(&w).expect("serialize failed");
        let w2: Wrapper = from_str(&xml2).expect("re-parse failed");
        assert_eq!(w, w2);
    }
}
