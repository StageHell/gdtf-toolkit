use serde::{Deserialize, Serialize};

use crate::gdtf_model::basic_types::{Float, PhysicalUnit};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct SubphysicalUnit {
    #[serde(rename = "@Type")]
    pub physical_type: Type,
    #[serde(rename = "@PhysicalUnit")]
    pub physical_unit: PhysicalUnit,
    #[serde(rename = "@PhysicalFrom")]
    pub physical_from: Float,
    #[serde(rename = "@PhysicalTo", default = "default_physical_to")]
    pub physical_to: Float,
}
fn default_physical_to() -> Float {
    Float(1.0)
}

/// The type of a sub-physical unit, describing how a physical property is subdivided.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Type {
    PlacementOffset,
    Amplitude,
    AmplitudeMin,
    AmplitudeMax,
    Duration,
    DutyCycle,
    TimeOffset,
    MinimumOpening,
    Value,
    RatioHorizontal,
    RatioVertical,
}

impl Type {
    /// Returns the string representation of this type variant.
    pub fn as_str(self) -> &'static str {
        match self {
            Type::PlacementOffset => "PlacementOffset",
            Type::Amplitude => "Amplitude",
            Type::AmplitudeMin => "AmplitudeMin",
            Type::AmplitudeMax => "AmplitudeMax",
            Type::Duration => "Duration",
            Type::DutyCycle => "DutyCycle",
            Type::TimeOffset => "TimeOffset",
            Type::MinimumOpening => "MinimumOpening",
            Type::Value => "Value",
            Type::RatioHorizontal => "RatioHorizontal",
            Type::RatioVertical => "RatioVertical",
        }
    }
}

impl std::str::FromStr for Type {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "PlacementOffset" => Ok(Type::PlacementOffset),
            "Amplitude" => Ok(Type::Amplitude),
            "AmplitudeMin" => Ok(Type::AmplitudeMin),
            "AmplitudeMax" => Ok(Type::AmplitudeMax),
            "Duration" => Ok(Type::Duration),
            "DutyCycle" => Ok(Type::DutyCycle),
            "TimeOffset" => Ok(Type::TimeOffset),
            "MinimumOpening" => Ok(Type::MinimumOpening),
            "Value" => Ok(Type::Value),
            "RatioHorizontal" => Ok(Type::RatioHorizontal),
            "RatioVertical" => Ok(Type::RatioVertical),
            other => Err(format!(
                "invalid Type value: '{other}' (expected one of: PlacementOffset, Amplitude, ...)"
            )),
        }
    }
}
#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::*;

    #[test]
    fn parse_from_string() {
        let result = Type::from_str("Amplitude");
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result, Type::Amplitude);
    }
}
