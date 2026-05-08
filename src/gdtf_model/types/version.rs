use serde::{Deserialize, Serialize};
use std::str::FromStr;

use crate::gdtf_model::basic_types::Uint;

/// A GDTF version number consisting of a `major.minor` pair.
///
/// Parsed from strings like `"1.2"`. Three-part versions are rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Version {
    /// Major version number.
    pub major: Uint,
    /// Minor version number.
    pub minor: Uint,
}

impl FromStr for Version {
    type Err = String;

    fn from_str(version_str: &str) -> Result<Self, Self::Err> {
        let mut parts = version_str.split('.');

        let major: Uint = parts
            .next()
            .ok_or_else(|| "missing major".to_string())?
            .parse()
            .map_err(|_| "invalid major".to_string())?;

        let minor: Uint = parts
            .next()
            .ok_or_else(|| "missing minor".to_string())?
            .parse()
            .map_err(|_| "invalid minor".to_string())?;

        if parts.next().is_some() {
            return Err("too many version components".to_string());
        }

        Ok(Version { major, minor })
    }
}

impl Version {
    /// Parses a `"major.minor"` version string.
    pub fn parse(version_str: &str) -> Result<Version, String> {
        Version::from_str(version_str)
    }
}
impl Serialize for Version {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&format!("{}.{}", self.major, self.minor))
    }
}

impl<'de> Deserialize<'de> for Version {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_from_string() {
        let result = Version::parse("1.2").unwrap();
        assert_eq!(result.major, Uint(1));
        assert_eq!(result.minor, Uint(2));
    }

    #[test]
    fn parse_via_std_parse() {
        let v: Version = "1.2".parse().unwrap();
        assert_eq!(
            v,
            Version {
                major: Uint(1),
                minor: Uint(2)
            }
        );
    }

    #[test]
    fn rejects_extra_parts() {
        assert!("1.2.3".parse::<Version>().is_err());
    }
}
