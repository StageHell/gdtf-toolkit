use serde::{Deserialize, Serialize};

/// Physical measurement unit as defined in the GDTF spec.
///
/// Maps to the `PhysicalUnit` XML attribute on attributes and sub-physical units.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum PhysicalUnit {
    None,
    Percent,
    Length,            // (m)
    Mass,              // (kg)
    Time,              // (s)
    Temperature,       // (K)
    LuminousIntensity, // (cd)
    Angle,             // (degree)
    Force,             // (N)
    Frequency,         // (Hz)
    Current,           // (A)
    Voltage,           // (V)
    Power,             // (W)
    Energy,            // (J)
    Area,              // (m²)
    Volume,            // (m³)
    Speed,             // (m/s)
    Acceleration,      // (m/s²)
    AngularSpeed,      // (degree/s)
    AngularAccc,       // (degree/s²)
    WaveLength,        // (nm)
    ColorComponent,
}

impl Default for PhysicalUnit {
    fn default() -> Self {
        PhysicalUnit::None
    }
}

impl PhysicalUnit {
    /// Returns the string representation of this physical unit (e.g. `"Percent"`, `"Length"`).
    pub fn as_str(&self) -> &'static str {
        match self {
            PhysicalUnit::None => "None",
            PhysicalUnit::Percent => "Percent",
            PhysicalUnit::Length => "Length",
            PhysicalUnit::Mass => "Mass",
            PhysicalUnit::Time => "Time",
            PhysicalUnit::Temperature => "Temperature",
            PhysicalUnit::LuminousIntensity => "LuminousIntensity",
            PhysicalUnit::Angle => "Angle",
            PhysicalUnit::Force => "Force",
            PhysicalUnit::Frequency => "Frequency",
            PhysicalUnit::Current => "Current",
            PhysicalUnit::Voltage => "Voltage",
            PhysicalUnit::Power => "Power",
            PhysicalUnit::Energy => "Energy",
            PhysicalUnit::Area => "Area",
            PhysicalUnit::Volume => "Volume",
            PhysicalUnit::Speed => "Speed",
            PhysicalUnit::Acceleration => "Acceleration",
            PhysicalUnit::AngularSpeed => "AngularSpeed",
            PhysicalUnit::AngularAccc => "AngularAccc",
            PhysicalUnit::WaveLength => "WaveLength",
            PhysicalUnit::ColorComponent => "ColorComponent",
        }
    }
}

impl std::str::FromStr for PhysicalUnit {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "None" => Ok(PhysicalUnit::None),
            "Percent" => Ok(PhysicalUnit::Percent),
            "Length" => Ok(PhysicalUnit::Length),
            "Mass" => Ok(PhysicalUnit::Mass),
            "Time" => Ok(PhysicalUnit::Time),
            "Temperature" => Ok(PhysicalUnit::Temperature),
            "LuminousIntensity" => Ok(PhysicalUnit::LuminousIntensity),
            "Angle" => Ok(PhysicalUnit::Angle),
            "Force" => Ok(PhysicalUnit::Force),
            "Frequency" => Ok(PhysicalUnit::Frequency),
            "Current" => Ok(PhysicalUnit::Current),
            "Voltage" => Ok(PhysicalUnit::Voltage),
            "Power" => Ok(PhysicalUnit::Power),
            "Energy" => Ok(PhysicalUnit::Energy),
            "Area" => Ok(PhysicalUnit::Area),
            "Volume" => Ok(PhysicalUnit::Volume),
            "Speed" => Ok(PhysicalUnit::Speed),
            "Acceleration" => Ok(PhysicalUnit::Acceleration),
            "AngularSpeed" => Ok(PhysicalUnit::AngularSpeed),
            "AngularAccc" => Ok(PhysicalUnit::AngularAccc),
            "WaveLength" => Ok(PhysicalUnit::WaveLength),
            "ColorComponent" => Ok(PhysicalUnit::ColorComponent),
            other => Err(format!("invalid PhysicalUnit value: '{other}'")),
        }
    }
}
