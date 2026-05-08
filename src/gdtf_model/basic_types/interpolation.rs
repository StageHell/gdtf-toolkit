use serde::de::{Error as DeError, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::str::FromStr;

/// Interpolation scheme used when interpolating from the previous value.
/// Allowed XML values: "Linear", "Step", "Log".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interpolation {
    Linear,
    Step,
    Log,
}

impl Default for Interpolation {
    fn default() -> Self {
        Interpolation::Linear
    }
}

impl fmt::Display for Interpolation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Interpolation::Linear => "Linear",
            Interpolation::Step => "Step",
            Interpolation::Log => "Log",
        };
        write!(f, "{}", s)
    }
}

impl FromStr for Interpolation {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Linear" => Ok(Interpolation::Linear),
            "Step" => Ok(Interpolation::Step),
            "Log" => Ok(Interpolation::Log),
            _ => Err(()),
        }
    }
}

// Manual Serialize: represent as string tokens in XML/JSON
impl Serialize for Interpolation {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

// Manual Deserialize: accept the exact string tokens and map to enum
impl<'de> Deserialize<'de> for Interpolation {
    fn deserialize<D>(deserializer: D) -> Result<Interpolation, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct InterpolationVisitor;

        impl<'v> Visitor<'v> for InterpolationVisitor {
            type Value = Interpolation;

            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                write!(f, "one of: Linear, Step, Log")
            }

            fn visit_str<E>(self, v: &str) -> Result<Interpolation, E>
            where
                E: DeError,
            {
                Interpolation::from_str(v)
                    .map_err(|_| DeError::custom(format!("invalid Interpolation: {}", v)))
            }
        }

        deserializer.deserialize_str(InterpolationVisitor)
    }
}
