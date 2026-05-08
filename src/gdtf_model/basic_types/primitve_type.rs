/// The type of 3D primitive used to represent a model or geometry, per GDTF.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PrimitiveType {
    Undefined,
    Cube,
    Cylinder,
    Sphere,
    Base,
    Yoke,
    Head,
    Scanner,
    Conventional,
    Pigtail,
    Base1_1,
    Scanner1_1,
    Conventional1_1,
}

impl Default for PrimitiveType {
    fn default() -> Self {
        PrimitiveType::Undefined
    }
}

impl std::fmt::Display for PrimitiveType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let s = match self {
            PrimitiveType::Undefined => "Undefined",
            PrimitiveType::Cube => "Cube",
            PrimitiveType::Cylinder => "Cylinder",
            PrimitiveType::Sphere => "Sphere",
            PrimitiveType::Base => "Base",
            PrimitiveType::Yoke => "Yoke",
            PrimitiveType::Head => "Head",
            PrimitiveType::Scanner => "Scanner",
            PrimitiveType::Conventional => "Conventional",
            PrimitiveType::Pigtail => "Pigtail",
            PrimitiveType::Base1_1 => "Base1_1",
            PrimitiveType::Scanner1_1 => "Scanner1_1",
            PrimitiveType::Conventional1_1 => "Conventional1_1",
        };
        write!(f, "{}", s)
    }
}

impl std::str::FromStr for PrimitiveType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Undefined" => Ok(PrimitiveType::Undefined),
            "Cube" => Ok(PrimitiveType::Cube),
            "Cylinder" => Ok(PrimitiveType::Cylinder),
            "Sphere" => Ok(PrimitiveType::Sphere),
            "Base" => Ok(PrimitiveType::Base),
            "Yoke" => Ok(PrimitiveType::Yoke),
            "Head" => Ok(PrimitiveType::Head),
            "Scanner" => Ok(PrimitiveType::Scanner),
            "Conventional" => Ok(PrimitiveType::Conventional),
            "Pigtail" => Ok(PrimitiveType::Pigtail),
            "Base1_1" => Ok(PrimitiveType::Base1_1),
            "Scanner1_1" => Ok(PrimitiveType::Scanner1_1),
            "Conventional1_1" => Ok(PrimitiveType::Conventional1_1),
            _ => Err(()),
        }
    }
}

use std::str::FromStr;

use serde::de::{Error as DeError, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

impl Serialize for PrimitiveType {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for PrimitiveType {
    fn deserialize<D>(deserializer: D) -> Result<PrimitiveType, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct PTVisitor;

        impl<'v> Visitor<'v> for PTVisitor {
            type Value = PrimitiveType;

            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                write!(f, "one of the defined primitive type tokens")
            }

            fn visit_str<E>(self, v: &str) -> Result<PrimitiveType, E>
            where
                E: DeError,
            {
                PrimitiveType::from_str(v)
                    .map_err(|_| DeError::custom(format!("invalid PrimitiveType: {}", v)))
            }
        }

        deserializer.deserialize_str(PTVisitor)
    }
}
