use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as DeError};

/// A DMX value in the GDTF spec format: `Uint/n` (byte-mirroring) or `Uint/ns` (byte-shifting).
/// The special literal "None" represents no value.
///
/// Examples: `"255/1"`, `"128/2s"`, `"0/1"`, `"None"`
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DmxValue {
    /// No value (special "None" literal)
    None,
    /// A concrete DMX value with byte count and conversion mode.
    Value {
        value: u32,
        byte_count: u8,
        /// When true, byte-shifting is used; when false, byte-mirroring.
        byte_shifting: bool,
    },
}

impl Default for DmxValue {
    fn default() -> Self {
        DmxValue::None
    }
}

impl fmt::Display for DmxValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            DmxValue::None => write!(f, "None"),
            DmxValue::Value {
                value,
                byte_count,
                byte_shifting,
            } => {
                if *byte_shifting {
                    write!(f, "{}/{byte_count}s", value)
                } else {
                    write!(f, "{}/{byte_count}", value)
                }
            }
        }
    }
}

impl FromStr for DmxValue {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        if s == "None" {
            return Ok(DmxValue::None);
        }

        // Try to parse "Uint/ns" or "Uint/n"
        let (value_part, rest) = s
            .split_once('/')
            .ok_or_else(|| format!("DmxValue missing '/': '{s}'"))?;

        let value: u32 = value_part
            .parse()
            .map_err(|e| format!("DmxValue invalid value '{value_part}': {e}"))?;

        let (byte_count_str, byte_shifting) = if rest.ends_with('s') {
            (&rest[..rest.len() - 1], true)
        } else {
            (rest, false)
        };

        let byte_count: u8 = byte_count_str
            .parse()
            .map_err(|e| format!("DmxValue invalid byte count '{byte_count_str}': {e}"))?;

        Ok(DmxValue::Value {
            value,
            byte_count,
            byte_shifting,
        })
    }
}

impl Serialize for DmxValue {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for DmxValue {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        DmxValue::from_str(&s).map_err(DeError::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_none() {
        let v: DmxValue = "None".parse().unwrap();
        assert_eq!(v, DmxValue::None);
        assert_eq!(v.to_string(), "None");
    }

    #[test]
    fn parse_byte_mirroring() {
        let v: DmxValue = "255/1".parse().unwrap();
        assert_eq!(
            v,
            DmxValue::Value {
                value: 255,
                byte_count: 1,
                byte_shifting: false
            }
        );
        assert_eq!(v.to_string(), "255/1");
    }

    #[test]
    fn parse_byte_shifting() {
        let v: DmxValue = "128/2s".parse().unwrap();
        assert_eq!(
            v,
            DmxValue::Value {
                value: 128,
                byte_count: 2,
                byte_shifting: true
            }
        );
        assert_eq!(v.to_string(), "128/2s");
    }

    #[test]
    fn parse_zero() {
        let v: DmxValue = "0/1".parse().unwrap();
        assert_eq!(
            v,
            DmxValue::Value {
                value: 0,
                byte_count: 1,
                byte_shifting: false
            }
        );
    }

    #[test]
    fn rejects_invalid() {
        assert!("notanumber".parse::<DmxValue>().is_err());
        assert!("255".parse::<DmxValue>().is_err());
    }

    #[test]
    fn default_is_none() {
        assert_eq!(DmxValue::default(), DmxValue::None);
    }

    #[test]
    fn serde_roundtrip_none() {
        let v = DmxValue::None;
        let json = serde_json::to_string(&v).unwrap();
        let v2: DmxValue = serde_json::from_str(&json).unwrap();
        assert_eq!(v, v2);
    }

    #[test]
    fn serde_roundtrip_value() {
        let v = DmxValue::Value {
            value: 100,
            byte_count: 2,
            byte_shifting: false,
        };
        let json = serde_json::to_string(&v).unwrap();
        let v2: DmxValue = serde_json::from_str(&json).unwrap();
        assert_eq!(v, v2);
    }
}
