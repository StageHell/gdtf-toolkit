use std::str::FromStr;

use derive_more::Display;
use serde::{Deserialize, Serialize};

use crate::gdtf_model::basic_types::Float;

/// A 2D coordinate parsed from a `"x,y"` comma-separated XML attribute string.
#[derive(Debug, Clone, Copy, PartialEq, Display)]
#[display("{},{}", x, y)]
pub struct Coordinate {
    /// The X component of the coordinate.
    pub x: Float,
    /// The Y component of the coordinate.
    pub y: Float,
}

impl Coordinate {
    /// Creates a new `Coordinate` from its components.
    pub fn new(x: Float, y: Float) -> Self {
        Coordinate { x, y }
    }
}

impl FromStr for Coordinate {
    type Err = String;

    /// Parses a `"x,y"` string (e.g. `"0.500000,1.000000"`).
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<&str> = s.splitn(2, ',').collect();
        if parts.len() != 2 {
            return Err(format!("expected 'x,y' format, got '{}'", s));
        }
        let x = parts[0]
            .trim()
            .parse::<Float>()
            .map_err(|e| format!("invalid x coordinate: {}", e))?;
        let y = parts[1]
            .trim()
            .parse::<Float>()
            .map_err(|e| format!("invalid y coordinate: {}", e))?;
        Ok(Coordinate { x, y })
    }
}

impl Default for Coordinate {
    fn default() -> Self {
        Coordinate {
            x: Float(0.0),
            y: Float(0.0),
        }
    }
}

impl<'de> Deserialize<'de> for Coordinate {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s: String = Deserialize::deserialize(deserializer)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}

impl Serialize for Coordinate {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&format!("{},{}", self.x, self.y))
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::*;

    #[test]
    fn parses_coordinate_string() {
        let c = Coordinate::from_str("0.500000,1.000000").unwrap();
        assert_eq!(c.x, Float(0.5));
        assert_eq!(c.y, Float(1.0));
    }

    #[test]
    fn parses_zero_coordinate() {
        let c = Coordinate::from_str("0.000000,0.000000").unwrap();
        assert_eq!(c.x, Float(0.0));
        assert_eq!(c.y, Float(0.0));
    }

    #[test]
    fn rejects_invalid_format() {
        assert!("0.5".parse::<Coordinate>().is_err());
        assert!("abc,def".parse::<Coordinate>().is_err());
    }

    #[test]
    fn roundtrips_via_serde() {
        use quick_xml::{de::from_str, se::to_string};

        #[derive(Debug, PartialEq, Serialize, Deserialize)]
        struct Wrapper {
            #[serde(rename = "@P")]
            p: Coordinate,
        }

        let xml = r#"<Wrapper P="0.500000,1.000000"/>"#;
        let w: Wrapper = from_str(xml).expect("parse failed");
        assert_eq!(w.p.x, Float(0.5));
        assert_eq!(w.p.y, Float(1.0));

        let xml2 = to_string(&w).expect("serialize failed");
        let w2: Wrapper = from_str(&xml2).expect("re-parse failed");
        assert_eq!(w, w2);
    }
}
