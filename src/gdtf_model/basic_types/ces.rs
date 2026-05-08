use serde::de::{Error as DeError, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};
use std::fmt;
use std::str::FromStr;

/// Represents a color sample token "CES01" .. "CES99".
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Ces(u8);

impl Ces {
    /// Create a new ColorSample if `n` is in 1..=99.
    pub fn new(n: u8) -> Result<Self, String> {
        if (1..=99).contains(&n) {
            Ok(Ces(n))
        } else {
            Err(format!("ColorSample out of range: {}", n))
        }
    }

    /// Returns the numeric part (1..=99).
    pub fn value(self) -> u8 {
        self.0
    }
}

impl Default for Ces {
    fn default() -> Self {
        Ces(1) // CES01
    }
}

impl fmt::Display for Ces {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CES{:02}", self.0)
    }
}

impl FromStr for Ces {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // Expect exactly "CES" followed by two digits (or one/two digits)
        if !s.starts_with("CES") {
            return Err(format!("invalid ColorSample prefix: {}", s));
        }
        let num_part = &s[3..];
        // allow "CES1" or "CES01" etc., but require numeric and 1..=99
        match num_part.parse::<u8>() {
            Ok(n) if (1..=99).contains(&n) => Ok(Ces(n)),
            _ => Err(format!("invalid ColorSample value: {}", s)),
        }
    }
}

// Manual Serialize -> string like "CES01"
impl Serialize for Ces {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

// Manual Deserialize <- string like "CES01"
impl<'de> Deserialize<'de> for Ces {
    fn deserialize<D>(deserializer: D) -> Result<Ces, D::Error>
    where
        D: Deserializer<'de>,
    {
        struct ColorSampleVisitor;

        impl<'v> Visitor<'v> for ColorSampleVisitor {
            type Value = Ces;

            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                write!(f, "a color sample string in the form CES01 .. CES99")
            }

            fn visit_str<E>(self, v: &str) -> Result<Ces, E>
            where
                E: DeError,
            {
                Ces::from_str(v).map_err(|e| DeError::custom(e))
            }
        }

        deserializer.deserialize_str(ColorSampleVisitor)
    }
}
