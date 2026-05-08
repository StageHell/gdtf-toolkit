use std::fmt;
use std::str::FromStr;

use serde::de::{Error as DeError, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A DMX address in GDTF format: either a plain integer or `"Universe.Address"`.
///
/// # Components
///
/// * `universe` — DMX universe number (≥ 1)
/// * `address` — DMX channel address (1–512)
///
/// # Examples
///
/// | Input         | universe | address |
/// |---------------|----------|---------|
/// | `"1"`         | 1        | 1       |
/// | `"2.100"`     | 2        | 100     |
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct DmxAddress {
    /// DMX universe number (1-based).
    pub universe: u16,
    /// DMX channel address in the range 1–512.
    pub address: u16,
}

impl DmxAddress {
    /// Creates a `DmxAddress` in universe 1.
    pub fn new(address: u16) -> Self {
        DmxAddress {
            universe: 1,
            address,
        }
    }

    /// Creates a `DmxAddress` with an explicit universe and address.
    pub fn with_universe(universe: u16, address: u16) -> Self {
        DmxAddress { universe, address }
    }
}

impl fmt::Display for DmxAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}", self.universe, self.address)
    }
}

impl FromStr for DmxAddress {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        if let Some((universe_str, address_str)) = s.split_once('.') {
            let universe: u16 = universe_str
                .trim()
                .parse()
                .map_err(|e| format!("invalid universe '{universe_str}': {e}"))?;
            let address: u16 = address_str
                .trim()
                .parse()
                .map_err(|e| format!("invalid address '{address_str}': {e}"))?;
            if universe < 1 {
                return Err("universe must be >= 1".to_string());
            }
            if !(1..=512).contains(&address) {
                return Err("address must be between 1 and 512".to_string());
            }
            Ok(DmxAddress { universe, address })
        } else {
            let address: u16 = s
                .parse()
                .map_err(|e| format!("invalid DMX address '{s}': {e}"))?;
            if !(1..=512).contains(&address) {
                return Err("address must be between 1 and 512".to_string());
            }
            Ok(DmxAddress {
                universe: 1,
                address,
            })
        }
    }
}

impl Serialize for DmxAddress {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for DmxAddress {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct DmxAddressVisitor;
        impl<'v> Visitor<'v> for DmxAddressVisitor {
            type Value = DmxAddress;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a DMX address (integer or universe.address)")
            }
            fn visit_str<E: DeError>(self, v: &str) -> Result<Self::Value, E> {
                DmxAddress::from_str(v).map_err(E::custom)
            }
            fn visit_i64<E: DeError>(self, v: i64) -> Result<Self::Value, E> {
                DmxAddress::from_str(&v.to_string()).map_err(E::custom)
            }
            fn visit_u64<E: DeError>(self, v: u64) -> Result<Self::Value, E> {
                DmxAddress::from_str(&v.to_string()).map_err(E::custom)
            }
        }
        deserializer.deserialize_any(DmxAddressVisitor)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_plain_address() {
        let a: DmxAddress = "42".parse().unwrap();
        assert_eq!(a.universe, 1);
        assert_eq!(a.address, 42);
    }

    #[test]
    fn parse_universe_address() {
        let a: DmxAddress = "2.100".parse().unwrap();
        assert_eq!(a.universe, 2);
        assert_eq!(a.address, 100);
    }

    #[test]
    fn rejects_out_of_range() {
        assert!("0.100".parse::<DmxAddress>().is_err());
        assert!("1.513".parse::<DmxAddress>().is_err());
        assert!("0".parse::<DmxAddress>().is_err());
    }
}
