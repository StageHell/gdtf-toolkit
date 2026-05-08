use serde::de::{Error as DeError, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::str::FromStr;

/// The type of light source (lamp) used in a fixture, per the GDTF spec.
///
/// Used in the `<Beam>` geometry element.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LampType {
    #[default]
    Discharge,
    Tungsten,
    Halogen,
    LED,
}

impl fmt::Display for LampType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            LampType::Discharge => write!(f, "Discharge"),
            LampType::Tungsten => write!(f, "Tungsten"),
            LampType::Halogen => write!(f, "Halogen"),
            LampType::LED => write!(f, "LED"),
        }
    }
}

impl FromStr for LampType {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "Discharge" => Ok(LampType::Discharge),
            "Tungsten" => Ok(LampType::Tungsten),
            "Halogen" => Ok(LampType::Halogen),
            "LED" => Ok(LampType::LED),
            other => Err(format!("invalid LampType: '{other}'")),
        }
    }
}

impl Serialize for LampType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for LampType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct LampTypeVisitor;
        impl<'v> Visitor<'v> for LampTypeVisitor {
            type Value = LampType;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                write!(f, "one of: Discharge, Tungsten, Halogen, LED")
            }
            fn visit_str<E: DeError>(self, v: &str) -> Result<Self::Value, E> {
                LampType::from_str(v).map_err(E::custom)
            }
        }
        deserializer.deserialize_str(LampTypeVisitor)
    }
}
