use serde::de::{Error as DeError, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::str::FromStr;

/// Color space mode as defined in GDTF (Custom, sRGB, ProPhoto, ANSI).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Custom,
    SRGB,
    ProPhoto,
    ANSI,
}

impl Default for Mode {
    fn default() -> Self {
        Mode::SRGB
    }
}

impl fmt::Display for Mode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            Mode::Custom => "Custom",
            Mode::SRGB => "sRGB",
            Mode::ProPhoto => "ProPhoto",
            Mode::ANSI => "ANSI",
        };
        write!(f, "{}", s)
    }
}

impl FromStr for Mode {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Custom" => Ok(Mode::Custom),
            "sRGB" => Ok(Mode::SRGB),
            "ProPhoto" => Ok(Mode::ProPhoto),
            "ANSI" => Ok(Mode::ANSI),
            _ => Err(()),
        }
    }
}

impl Serialize for Mode {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for Mode {
    fn deserialize<D>(deserializer: D) -> Result<Mode, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ModeVisitor;

        impl<'v> Visitor<'v> for ModeVisitor {
            type Value = Mode;

            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                write!(f, "one of: Custom, sRGB, ProPhoto, ANSI")
            }

            fn visit_str<E>(self, v: &str) -> Result<Mode, E>
            where
                E: DeError,
            {
                Mode::from_str(v).map_err(|_| DeError::custom(format!("invalid Mode: {}", v)))
            }
        }

        deserializer.deserialize_str(ModeVisitor)
    }
}
