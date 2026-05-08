use serde::{Deserialize, Serialize};

use crate::gdtf_model::basic_types::{
    Ces, ColorCie, Float, Int, Interpolation, Mode, Name, Uint,
};

/// Root container for the `<PhysicalDescriptions>` section of a GDTF fixture type.
///
/// Holds emitters, filters, color spaces, gamuts, DMX profiles, CRI, connectors,
/// and physical properties (temperature, weight, power consumption, leg height).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PhysicalDescriptions {
    #[serde(rename = "Emitters")]
    pub emitters: Option<Emitters>,

    #[serde(rename = "Filters")]
    pub filters: Option<Filters>,

    #[serde(rename = "ColorSpace")]
    pub color_space: Option<ColorSpace>,

    #[serde(rename = "AdditionalColorSpaces")]
    pub additional_color_spaces: Option<AdditionalColorSpaces>,

    #[serde(rename = "Gamuts")]
    pub gamuts: Option<GamutCollect>,

    #[serde(rename = "DMXProfiles")]
    pub dmx_profiles: Option<DMXProfiles>,

    #[serde(rename = "CRIs")]
    pub cris: Option<CRIs>,

    #[serde(rename = "Connectors")]
    pub connectors: Option<Connectors>,

    #[serde(rename = "Properties")]
    pub properties: Option<Properties>,
}

/// Container for `<Emitters>` — the list of LED/light emitter definitions.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Emitters {
    #[serde(rename = "Emitter", default)]
    pub items: Vec<Emitter>,
}

/// A single emitter (LED or lamp) with its color, wavelength, diode part, and spectral measurements.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Emitter {
    #[serde(rename = "@Name")]
    pub name: Name,

    #[serde(rename = "@Color")]
    pub color: ColorCie,

    #[serde(rename = "@DominantWaveLength")]
    pub dominant_wavelength: Option<Float>,

    #[serde(rename = "@DiodePart", default)]
    pub diode_part: String,

    /// Measurements for the emitter's spectral distribution.
    #[serde(rename = "Measurement", default)]
    pub measurements: Vec<Measurement>,
}

/// Container for `<Filters>` — the list of color/gobo filter definitions.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Filters {
    #[serde(rename = "Filter", default)]
    pub filters: Vec<Filter>,
}

/// A single filter with its color and spectral measurements.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Filter {
    #[serde(rename = "@Name")]
    pub name: Name,

    #[serde(rename = "@Color")]
    pub color: Option<ColorCie>,

    #[serde(rename = "Measurement", default)]
    pub measurements: Vec<Measurement>,
}

/// A spectral measurement for an emitter or filter at a given physical intensity.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Measurement {
    #[serde(rename = "@Physical")]
    pub physical: Float,

    #[serde(rename = "@LuminousIntensity", default)]
    pub luminous_intensity: Float,

    #[serde(rename = "@Transmission", default)]
    pub transmission: Float,

    #[serde(rename = "@InterpolationTo", default)]
    pub interpolation_to: Interpolation,

    #[serde(rename = "MeasurementPoint", default)]
    pub measurement_points: Vec<MeasurementPoint>,
}

/// A single point on a spectral measurement curve (wavelength vs. energy).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MeasurementPoint {
    #[serde(rename = "@WaveLength")]
    pub wave_length: Float,

    #[serde(rename = "@Energy")]
    pub energy: Float,
}

/// Container for `<AdditionalColorSpaces>` — color spaces beyond the standard ones.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AdditionalColorSpaces {
    #[serde(rename = "ColorSpace", default)]
    pub color_spaces: Vec<ColorSpace>,
}

/// A color space definition with its primaries and white point.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ColorSpace {
    #[serde(rename = "@Name", default)]
    pub name: Name,

    #[serde(rename = "@Mode")]
    pub mode: Mode,

    #[serde(rename = "@Red")]
    pub red: Option<ColorCie>,

    #[serde(rename = "@Green")]
    pub green: Option<ColorCie>,

    #[serde(rename = "@Blue")]
    pub blue: Option<ColorCie>,

    #[serde(rename = "@WhitePoint")]
    pub white_point: Option<ColorCie>,
}

/// Container for `<Gamuts>` — collections of gamut points.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct GamutCollect {
    #[serde(rename = "Gamut", default)]
    pub gamuts: Vec<Gamut>,
}

/// A single gamut defined by a set of CIE color points.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Gamut {
    #[serde(rename = "@Name")]
    pub name: Name,

    #[serde(rename = "Point", default)]
    pub points: Vec<ColorCie>,
}

/// Container for `<DMXProfiles>` — DMX→physical mapping curve definitions.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DMXProfiles {
    #[serde(rename = "DMXProfile", default)]
    pub profiles: Vec<DMXProfile>,
}

/// A single DMX profile curve defined by control points.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DMXProfile {
    #[serde(rename = "@Name")]
    pub name: Name,

    #[serde(rename = "Point", default)]
    pub points: Vec<Point>,
}

/// A point on a DMX profile curve.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Point {
    /// DMX percentage (0.0 to 100.0).
    #[serde(rename = "@DMXPercentage")]
    pub dmx_percentage: Float,

    /// Coefficient CFC0 for the DMX profile polynomial.
    #[serde(rename = "@CFC0")]
    pub cfc0: Float,

    /// Coefficient CFC1 for the DMX profile polynomial.
    #[serde(rename = "@CFC1")]
    pub cfc1: Float,

    /// Coefficient CFC2 for the DMX profile polynomial.
    #[serde(rename = "@CFC2")]
    pub cfc2: Float,

    /// Coefficient CFC3 for the DMX profile polynomial.
    #[serde(rename = "@CFC3")]
    pub cfc3: Float,
}

/// Container for `<CRIs>` — Color Rendering Index groups.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CRIs {
    #[serde(rename = "CRIGroup", default)]
    pub cris: Vec<CRIGroup>,
}

/// A group of CRI scores measured at a specific color temperature.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CRIGroup {
    #[serde(rename = "@ColorTemperature")]
    pub color_temperature: Float,

    #[serde(rename = "CRI", default)]
    pub scores: Vec<CRI>,
}

/// A single Color Rendering Index score for a given CES test color.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct CRI {
    #[serde(rename = "@CES")]
    pub ces: Ces,

    #[serde(rename = "@ColorRenderingIndex")]
    pub color_rendering_index: Uint,
}

/// Container for `<Connectors>` — power and data connector definitions.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Connectors {
    #[serde(rename = "Connector", default)]
    pub connectors: Vec<Connector>,
}

/// A single connector (power, DMX, network, etc.).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Connector {
    #[serde(rename = "@Name")]
    pub name: Name,

    #[serde(rename = "@Type")]
    pub connector_type: Name,

    #[serde(rename = "@DMXBreak")]
    pub dmx_break: Option<Uint>,

    /// Gender of the connector: -1 for female, 1 for male.
    #[serde(rename = "@Gender", default)]
    pub gender: Int,

    #[serde(rename = "@Length", default)]
    pub length: Float,
}

/// Container for `<Properties>` — operating temperature, weight, power consumption, leg height.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Properties {
    #[serde(rename = "OperatingTemperature")]
    pub operating_temperature: Option<OperatingTemperature>,

    #[serde(rename = "Weight")]
    pub weight: Option<Weight>,

    #[serde(rename = "PowerConsumption", default)]
    pub power_consumptions: Vec<PowerConsumption>,

    #[serde(rename = "LegHeight")]
    pub leg_height: Option<LegHeight>,
}

/// Power consumption information for a given connector.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct PowerConsumption {
    /// Power value. Unit: Watt.
    #[serde(rename = "@Value", default)]
    pub value: Float,

    /// Optional connector name.
    #[serde(rename = "@Connector", skip_serializing_if = "Option::is_none")]
    pub connector: Option<Name>,
}

/// Operating temperature range (low/high in °C).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct OperatingTemperature {
    #[serde(rename = "@Low", default)]
    pub low: Float,

    #[serde(rename = "@High", default = "temperature_default")]
    pub high: Float,
}

fn temperature_default() -> Float {
    Float(40.0)
}

/// Weight of the fixture in kilograms.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Weight {
    #[serde(rename = "@Value")]
    pub value: Float,
}

/// Leg height of the fixture in meters (e.g. for truss-mounting).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LegHeight {
    #[serde(rename = "@Value")]
    pub value: Float,
}

#[cfg(test)]
mod tests {
    use super::*;
    use quick_xml::de::from_str;

    #[test]
    fn parse_emitter_with_measurements() {
        let xml = r#"
<Emitters>
  <Emitter Name="Red" Color="0.686,0.291,100.0" DiodePart="" DominantWaveLength="0.0">
    <Measurement Physical="100.0" LuminousIntensity="1800.0" InterpolationTo="Linear"/>
    <Measurement Physical="50.0" LuminousIntensity="900.0" InterpolationTo="Linear">
      <MeasurementPoint WaveLength="630.0" Energy="0.8"/>
    </Measurement>
  </Emitter>
</Emitters>
"#;
        let emitters: Emitters = from_str(xml).expect("parse failed");
        assert_eq!(emitters.items.len(), 1);
        let e = &emitters.items[0];
        assert_eq!(e.name.to_string(), "Red");
        assert_eq!(e.measurements.len(), 2);
        assert_eq!(e.measurements[1].measurement_points.len(), 1);
    }

    #[test]
    fn parse_point_attribute() {
        let xml = r#"
<DMXProfile Name="Linear">
  <Point DMXPercentage="0.0" CFC0="0.0" CFC1="1.0" CFC2="0.0" CFC3="0.0"/>
  <Point DMXPercentage="100.0" CFC0="1.0" CFC1="0.0" CFC2="0.0" CFC3="0.0"/>
</DMXProfile>
"#;
        let profile: DMXProfile = from_str(xml).expect("parse failed");
        assert_eq!(profile.points.len(), 2);
        assert_eq!(profile.points[0].dmx_percentage, Float(0.0));
        assert_eq!(profile.points[1].dmx_percentage, Float(100.0));
    }

    #[test]
    fn parse_cri_group() {
        let xml = r#"
<CRIs>
  <CRIGroup ColorTemperature="6500.0">
    <CRI CES="CES01" ColorRenderingIndex="95"/>
    <CRI CES="CES02" ColorRenderingIndex="88"/>
  </CRIGroup>
</CRIs>
"#;
        let cris: CRIs = from_str(xml).expect("parse failed");
        assert_eq!(cris.cris.len(), 1);
        assert_eq!(cris.cris[0].scores.len(), 2);
        assert_eq!(cris.cris[0].scores[0].color_rendering_index, Uint(95));
    }

    #[test]
    fn parse_connectors() {
        let xml = r#"
<Connectors>
  <Connector Name="DMX In" Type="XLR5" DMXBreak="0" Gender="-1" Length="0.0"/>
</Connectors>
"#;
        let connectors: Connectors = from_str(xml).expect("parse failed");
        assert_eq!(connectors.connectors.len(), 1);
        let c = &connectors.connectors[0];
        assert_eq!(c.name.to_string(), "DMX In");
        assert_eq!(c.connector_type.to_string(), "XLR5");
        assert_eq!(c.gender, Int(-1));
    }

    #[test]
    fn parse_properties() {
        let xml = r#"
<Properties>
  <OperatingTemperature Low="-20.0" High="45.0"/>
  <Weight Value="16.5"/>
  <PowerConsumption Value="500.0" Connector="PowerCON"/>
  <PowerConsumption Value="50.0"/>
  <LegHeight Value="0.005"/>
</Properties>
"#;
        let props: Properties = from_str(xml).expect("parse failed");
        let ot = props.operating_temperature.unwrap();
        assert_eq!(ot.low, Float(-20.0));
        assert_eq!(ot.high, Float(45.0));
        assert_eq!(props.weight.unwrap().value, Float(16.5));
        assert_eq!(props.leg_height.unwrap().value, Float(0.005));
        assert_eq!(props.power_consumptions.len(), 2);
        assert_eq!(props.power_consumptions[0].value, Float(500.0));
    }

    #[test]
    fn parse_operating_temperature_defaults() {
        let xml = r#"
<Properties>
  <OperatingTemperature/>
</Properties>
"#;
        let props: Properties = from_str(xml).expect("parse failed");
        let ot = props.operating_temperature.unwrap();
        assert_eq!(ot.low, Float(0.0));
        assert_eq!(ot.high, Float(40.0));
    }
}
