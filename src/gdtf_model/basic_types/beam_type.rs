use serde::de::{Error as DeError, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::str::FromStr;

/// The type of beam produced by a fixture, as defined in the GDTF spec.
///
/// Used in the `<Beam>` geometry element to describe optical output shape.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum BeamType {
    #[default]
    Wash,
    Spot,
    None,
    Rectangle,
    PC,
    Fresnel,
    Glow,
}

impl fmt::Display for BeamType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BeamType::Wash => write!(f, "Wash"),
            BeamType::Spot => write!(f, "Spot"),
            BeamType::None => write!(f, "None"),
            BeamType::Rectangle => write!(f, "Rectangle"),
            BeamType::PC => write!(f, "PC"),
            BeamType::Fresnel => write!(f, "Fresnel"),
            BeamType::Glow => write!(f, "Glow"),
        }
    }
}

impl FromStr for BeamType {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "Wash" => Ok(BeamType::Wash),
            "Spot" => Ok(BeamType::Spot),
            "None" => Ok(BeamType::None),
            "Rectangle" => Ok(BeamType::Rectangle),
            "PC" => Ok(BeamType::PC),
            "Fresnel" => Ok(BeamType::Fresnel),
            "Glow" => Ok(BeamType::Glow),
            other => Err(format!("invalid BeamType: '{other}'")),
        }
    }
}

impl Serialize for BeamType {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for BeamType {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct BeamTypeVisitor;
        impl<'v> Visitor<'v> for BeamTypeVisitor {
            type Value = BeamType;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                write!(f, "one of: Wash, Spot, None, Rectangle, PC, Fresnel, Glow")
            }
            fn visit_str<E: DeError>(self, v: &str) -> Result<Self::Value, E> {
                BeamType::from_str(v).map_err(E::custom)
            }
        }
        deserializer.deserialize_str(BeamTypeVisitor)
    }
}
