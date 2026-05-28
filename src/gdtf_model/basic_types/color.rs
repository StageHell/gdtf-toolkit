use std::str::FromStr;

use serde::{Deserialize, Serialize};

use crate::gdtf_model::basic_types::Float;

/// A CIE xyY color coordinate, parsed from a `"x,y,Y"` comma-separated XML attribute.
#[derive(Clone, Debug, PartialEq)]
pub struct ColorCie {
    /// CIE x chromaticity coordinate.
    pub x: Float,
    /// CIE y chromaticity coordinate.
    pub y: Float,
    /// Luminance (Y) value.
    pub y_luminance: Float,
}

impl ColorCie {
    /// Creates a new `ColorCie` from its components.
    pub fn new(x: Float, y: Float, y_luminance: Float) -> Self {
        ColorCie { x, y, y_luminance }
    }
}

impl FromStr for ColorCie {
    type Err = String;

    /// Parses a `"x,y,Y"` string (e.g. `"0.3127,0.3290,100.0"`).
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let parts: Vec<Float> = s
            .split(',')
            .map(|p| p.trim().parse().map_err(|_| "Invalid float"))
            .collect::<Result<Vec<_>, _>>()?;
        if parts.len() != 3 {
            return Err("Expected x,y,Y".to_string());
        }
        Ok(ColorCie::new(parts[0], parts[1], parts[2]))
    }
}

impl Default for ColorCie {
    fn default() -> Self {
        //White
        ColorCie {
            x: Float(0.3127),
            y: Float(0.3290),
            y_luminance: Float(100.0),
        }
    }
}
impl<'de> Deserialize<'de> for ColorCie {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s: String = Deserialize::deserialize(deserializer)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}

impl Serialize for ColorCie {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let s = format!("{},{},{}", self.x, self.y, self.y_luminance);
        serializer.serialize_str(&s)
    }
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::*;

    #[test]
    fn parse_from_string() {
        let result = ColorCie::from_str("3.2,4.2,5.3432").unwrap();
        assert_eq!(result, ColorCie::new(Float(3.2), Float(4.2), Float(5.3432)));
    }
}
