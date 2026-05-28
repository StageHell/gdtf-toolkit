use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as DeError};

/// A hexadecimal number as used in GDTF (e.g. for RDM ManufacturerID / DeviceModelID).
/// Stored as a `u32`; serialized/deserialized as a hex string like `"0x0820"` or `"0820"`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Hex(pub u32);

impl fmt::Display for Hex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:#010x}", self.0)
    }
}

impl FromStr for Hex {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        let hex_str = s
            .strip_prefix("0x")
            .or_else(|| s.strip_prefix("0X"))
            .unwrap_or(s);
        u32::from_str_radix(hex_str, 16)
            .map(Hex)
            .map_err(|e| format!("Invalid hex value '{s}': {e}"))
    }
}

impl Serialize for Hex {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for Hex {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        Hex::from_str(&s).map_err(DeError::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_with_prefix() {
        let h: Hex = "0x0820".parse().unwrap();
        assert_eq!(h, Hex(0x0820));
    }

    #[test]
    fn parse_without_prefix() {
        let h: Hex = "0820".parse().unwrap();
        assert_eq!(h, Hex(0x0820));
    }

    #[test]
    fn parse_zero() {
        let h: Hex = "0".parse().unwrap();
        assert_eq!(h, Hex(0));
    }

    #[test]
    fn display_format() {
        let h = Hex(0x0820);
        // Format: 0x + 8 hex digits
        assert_eq!(h.to_string(), "0x00000820");
    }

    #[test]
    fn rejects_invalid() {
        assert!("0xGGGG".parse::<Hex>().is_err());
        assert!("not_hex".parse::<Hex>().is_err());
    }

    #[test]
    fn default_is_zero() {
        assert_eq!(Hex::default(), Hex(0));
    }
}
