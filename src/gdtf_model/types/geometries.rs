//! Geometry tree types for GDTF fixtures.
//!
//! Each geometry node has common base attributes (`Name`, `Model`, `Position`) plus
//! type-specific attributes and recursive child geometries.
//!
//! # quick-xml limitation
//!
//! `#[serde(flatten)]` and `#[serde(rename = "$value")]` (used to capture child XML
//! elements into a `Vec`) cannot coexist in the same struct: the `flatten` layer
//! silently consumes XML events before `$value` can collect them.  To work around
//! this, each concrete geometry type has its fields inlined rather than composed
//! via a generic wrapper.

use serde::{Deserialize, Serialize};

use crate::gdtf_model::basic_types::{
    BeamType, DmxAddress, Float, Int, LampType, Matrix, Name, Node, Resource, Uint, Vector3,
};

// ---------------------------------------------------------------------------
// Top-level container
// ---------------------------------------------------------------------------

/// Container for the top-level geometry collection of a fixture type.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Geometries {
    #[serde(rename = "$value", default, skip_serializing_if = "Vec::is_empty")]
    pub items: Vec<Geometry>,
}

// ---------------------------------------------------------------------------
// Geometry enum
// ---------------------------------------------------------------------------

/// A single node in the fixture geometry tree.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Geometry {
    #[serde(rename = "Geometry")]
    Generic(GenericGeometry),
    #[serde(rename = "Axis")]
    Axis(AxisGeometry),
    #[serde(rename = "FilterBeam")]
    FilterBeam(FilterBeam),
    #[serde(rename = "FilterColor")]
    FilterColor(FilterColor),
    #[serde(rename = "FilterGobo")]
    FilterGobo(FilterGobo),
    #[serde(rename = "FilterShaper")]
    FilterShaper(FilterShaper),
    #[serde(rename = "Beam")]
    Beam(Beam),
    #[serde(rename = "MediaServerLayer")]
    MediaServerLayer(MediaServerLayer),
    #[serde(rename = "MediaServerCamera")]
    MediaServerCamera(MediaServerCamera),
    #[serde(rename = "MediaServerMaster")]
    MediaServerMaster(MediaServerMaster),
    #[serde(rename = "Display")]
    Display(Display),
    #[serde(rename = "GeometryReference")]
    GeometryReference(GeometryReference),
    #[serde(rename = "Laser")]
    Laser(Laser),
    #[serde(rename = "WiringObject")]
    WiringObject(WiringObject),
    #[serde(rename = "Inventory")]
    Inventory(Inventory),
    #[serde(rename = "Structure")]
    Structure(Structure),
    #[serde(rename = "Support")]
    Support(Support),
    #[serde(rename = "Magnet")]
    Magnet(Magnet),
}

impl Geometry {
    /// Returns the child geometries of this node.
    pub fn children(&self) -> &[Geometry] {
        match self {
            Geometry::Generic(g) => &g.children,
            Geometry::Axis(g) => &g.children,
            Geometry::FilterBeam(g) => &g.children,
            Geometry::FilterColor(g) => &g.children,
            Geometry::FilterGobo(g) => &g.children,
            Geometry::FilterShaper(g) => &g.children,
            Geometry::Beam(g) => &g.children,
            Geometry::MediaServerLayer(g) => &g.children,
            Geometry::MediaServerCamera(g) => &g.children,
            Geometry::MediaServerMaster(g) => &g.children,
            Geometry::Display(g) => &g.children,
            Geometry::GeometryReference(g) => &g.children,
            Geometry::Laser(g) => &g.children,
            Geometry::WiringObject(g) => &g.children,
            Geometry::Inventory(g) => &g.children,
            Geometry::Structure(g) => &g.children,
            Geometry::Support(g) => &g.children,
            Geometry::Magnet(g) => &g.children,
        }
    }

    /// Returns the `Name` attribute of this node, if set.
    pub fn name(&self) -> Option<&Name> {
        match self {
            Geometry::Generic(g) => g.name.as_ref(),
            Geometry::Axis(g) => g.name.as_ref(),
            Geometry::FilterBeam(g) => g.name.as_ref(),
            Geometry::FilterColor(g) => g.name.as_ref(),
            Geometry::FilterGobo(g) => g.name.as_ref(),
            Geometry::FilterShaper(g) => g.name.as_ref(),
            Geometry::Beam(g) => g.name.as_ref(),
            Geometry::MediaServerLayer(g) => g.name.as_ref(),
            Geometry::MediaServerCamera(g) => g.name.as_ref(),
            Geometry::MediaServerMaster(g) => g.name.as_ref(),
            Geometry::Display(g) => g.name.as_ref(),
            Geometry::GeometryReference(g) => g.name.as_ref(),
            Geometry::Laser(g) => g.name.as_ref(),
            Geometry::WiringObject(g) => g.name.as_ref(),
            Geometry::Inventory(g) => g.name.as_ref(),
            Geometry::Structure(g) => g.name.as_ref(),
            Geometry::Support(g) => g.name.as_ref(),
            Geometry::Magnet(g) => g.name.as_ref(),
        }
    }
}

// ---------------------------------------------------------------------------
// Macro: generate simple geometry structs (base attrs + children only)
// ---------------------------------------------------------------------------

macro_rules! simple_geometry {
    ($(#[$meta:meta])* $name:ident) => {
        $(#[$meta])*
        #[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
        pub struct $name {
            /// Unique name within the fixture type.
            #[serde(rename = "@Name", skip_serializing_if = "Option::is_none")]
            pub name: Option<Name>,

            /// Name of the 3-D model used to visualise this geometry.
            #[serde(rename = "@Model", skip_serializing_if = "Option::is_none")]
            pub model: Option<Name>,

            /// Transformation matrix (position & orientation) relative to parent.
            #[serde(rename = "@Position", default)]
            pub position: Matrix,

            /// Child geometries nested inside this node.
            #[serde(rename = "$value", default, skip_serializing_if = "Vec::is_empty")]
            pub children: Vec<Geometry>,
        }
    };
}

simple_geometry!(
    /// A generic geometry node with no type-specific attributes.
    GenericGeometry
);
simple_geometry!(
    /// A rotation axis geometry (pan/tilt pivot).
    AxisGeometry
);
simple_geometry!(
    /// Beam-shaping filter geometry.
    FilterBeam
);
simple_geometry!(
    /// Colour filter geometry.
    FilterColor
);
simple_geometry!(
    /// Gobo filter geometry.
    FilterGobo
);
simple_geometry!(
    /// Beam shaper (iris/blade) geometry.
    FilterShaper
);
simple_geometry!(
    /// Media server layer geometry.
    MediaServerLayer
);
simple_geometry!(
    /// Media server camera geometry.
    MediaServerCamera
);
simple_geometry!(
    /// Media server master geometry.
    MediaServerMaster
);
simple_geometry!(
    /// Magnetic attachment point geometry.
    Magnet
);

// ---------------------------------------------------------------------------
// Specialised geometry structs
// ---------------------------------------------------------------------------

fn default_luminous_flux() -> Float {
    Float(10000.0)
}
fn default_color_temperature() -> Float {
    Float(6000.0)
}
fn default_beam_angle() -> Float {
    Float(25.0)
}
fn default_field_angle() -> Float {
    Float(25.0)
}
fn default_throw_ratio() -> Float {
    Float(1.0)
}
fn default_rectangle_ratio() -> Float {
    Float(1.7777)
}
fn default_beam_radius() -> Float {
    Float(0.05)
}
fn default_color_rendering_index() -> Uint {
    Uint(100)
}

/// Beam geometry — the light-emitting component of a fixture.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Beam {
    /// Unique name within the fixture type.
    #[serde(rename = "@Name", skip_serializing_if = "Option::is_none")]
    pub name: Option<Name>,

    /// Name of the 3-D model used to visualise this geometry.
    #[serde(rename = "@Model", skip_serializing_if = "Option::is_none")]
    pub model: Option<Name>,

    /// Transformation matrix relative to parent.
    #[serde(rename = "@Position", default)]
    pub position: Matrix,

    /// Lamp technology.
    #[serde(rename = "@LampType", default)]
    pub lamp_type: LampType,

    /// Power drawn by the lamp. Unit: Watt.
    #[serde(rename = "@PowerConsumption", default = "default_power_consumption")]
    pub power_consumption: Float,

    /// Luminous flux. Unit: lm.
    #[serde(rename = "@LuminousFlux", default = "default_luminous_flux")]
    pub luminous_flux: Float,

    /// Colour temperature. Unit: K.
    #[serde(rename = "@ColorTemperature", default = "default_color_temperature")]
    pub color_temperature: Float,

    /// Beam angle (full-width at half-maximum). Unit: degree.
    #[serde(rename = "@BeamAngle", default = "default_beam_angle")]
    pub beam_angle: Float,

    /// Field angle. Unit: degree.
    #[serde(rename = "@FieldAngle", default = "default_field_angle")]
    pub field_angle: Float,

    /// Throw ratio (distance / beam width) for non-round beams.
    #[serde(rename = "@ThrowRatio", default = "default_throw_ratio")]
    pub throw_ratio: Float,

    /// Aspect ratio of a rectangular beam (width / height).
    #[serde(rename = "@RectangleRatio", default = "default_rectangle_ratio")]
    pub rectangle_ratio: Float,

    /// Radius of the beam exit aperture. Unit: m.
    #[serde(rename = "@BeamRadius", default = "default_beam_radius")]
    pub beam_radius: Float,

    /// Beam type.
    #[serde(rename = "@BeamType", default)]
    pub beam_type: BeamType,

    /// CRI value per TM-30 (0–100).
    #[serde(
        rename = "@ColorRenderingIndex",
        default = "default_color_rendering_index"
    )]
    pub color_rendering_index: Uint,

    /// Optional link to an emitter spectrum defined in `PhysicalDescriptions`.
    #[serde(rename = "@EmitterSpectrum", skip_serializing_if = "Option::is_none")]
    pub emitter_spectrum: Option<Node>,

    /// Child geometries nested inside this beam.
    #[serde(rename = "$value", default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Geometry>,
}

fn default_power_consumption() -> Float {
    Float(1000.0)
}

/// Display (screen) geometry — maps a texture to a surface.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Display {
    #[serde(rename = "@Name", skip_serializing_if = "Option::is_none")]
    pub name: Option<Name>,

    #[serde(rename = "@Model", skip_serializing_if = "Option::is_none")]
    pub model: Option<Name>,

    #[serde(rename = "@Position", default)]
    pub position: Matrix,

    /// Name of the texture resource mapped to this display surface.
    #[serde(rename = "@Texture", skip_serializing_if = "Option::is_none")]
    pub texture: Option<Resource>,

    #[serde(rename = "$value", default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Geometry>,
}

/// Geometry reference — reuses a top-level geometry definition.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct GeometryReference {
    #[serde(rename = "@Name", skip_serializing_if = "Option::is_none")]
    pub name: Option<Name>,

    #[serde(rename = "@Model", skip_serializing_if = "Option::is_none")]
    pub model: Option<Name>,

    #[serde(rename = "@Position", default)]
    pub position: Matrix,

    /// Name of the top-level geometry to reference.
    #[serde(rename = "@Geometry", skip_serializing_if = "Option::is_none")]
    pub geometry: Option<Name>,

    /// DMX break offsets for the referenced geometry's channels.
    #[serde(rename = "Break", default, skip_serializing_if = "Vec::is_empty")]
    pub breaks: Vec<GeometryBreak>,

    #[serde(rename = "$value", default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Geometry>,
}

/// Inventory geometry — represents a consumable item (e.g., extra lenses).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Inventory {
    #[serde(rename = "@Name", skip_serializing_if = "Option::is_none")]
    pub name: Option<Name>,

    #[serde(rename = "@Model", skip_serializing_if = "Option::is_none")]
    pub model: Option<Name>,

    #[serde(rename = "@Position", default)]
    pub position: Matrix,

    /// Default count for new objects.
    #[serde(rename = "@Count", skip_serializing_if = "Option::is_none")]
    pub count: Option<Int>,

    #[serde(rename = "$value", default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Geometry>,
}

/// Structure geometry — truss or support frame element.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Structure {
    #[serde(rename = "@Name", skip_serializing_if = "Option::is_none")]
    pub name: Option<Name>,

    #[serde(rename = "@Model", skip_serializing_if = "Option::is_none")]
    pub model: Option<Name>,

    #[serde(rename = "@Position", default)]
    pub position: Matrix,

    /// Name of another geometry linked to this structure.
    #[serde(rename = "@LinkedGeometry", skip_serializing_if = "Option::is_none")]
    pub linked_geometry: Option<Name>,

    /// `"CenterLineBased"` or `"Detail"`.
    #[serde(rename = "@StructureType", skip_serializing_if = "Option::is_none")]
    pub structure_type: Option<String>,

    /// `"TrussFramework"` or `"Tube"`.
    #[serde(rename = "@CrossSectionType", skip_serializing_if = "Option::is_none")]
    pub cross_section_type: Option<String>,

    /// Cross section height. Unit: m.
    #[serde(
        rename = "@CrossSectionHeight",
        skip_serializing_if = "Option::is_none"
    )]
    pub cross_section_height: Option<Float>,

    /// Cross section wall thickness. Unit: m.
    #[serde(
        rename = "@CrossSectionWallThickness",
        skip_serializing_if = "Option::is_none"
    )]
    pub cross_section_wall_thickness: Option<Float>,

    /// Truss cross section identifier string.
    #[serde(rename = "@TrussCrossSection", skip_serializing_if = "Option::is_none")]
    pub truss_cross_section: Option<String>,

    #[serde(rename = "$value", default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Geometry>,
}

/// Support geometry — rope or ground-support element.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Support {
    #[serde(rename = "@Name", skip_serializing_if = "Option::is_none")]
    pub name: Option<Name>,

    #[serde(rename = "@Model", skip_serializing_if = "Option::is_none")]
    pub model: Option<Name>,

    #[serde(rename = "@Position", default)]
    pub position: Matrix,

    /// `"Rope"` or `"GroundSupport"`.
    #[serde(rename = "@SupportType", skip_serializing_if = "Option::is_none")]
    pub support_type: Option<String>,

    /// Rope cross-section identifier.
    #[serde(rename = "@RopeCrossSection", skip_serializing_if = "Option::is_none")]
    pub rope_cross_section: Option<String>,

    /// Offset of the rope from bottom to top. Unit: meter. Only for Rope type.
    #[serde(rename = "@RopeOffset", skip_serializing_if = "Option::is_none")]
    pub rope_offset: Option<Vector3>,

    /// Load capacity in X direction. Unit: kg.
    #[serde(rename = "@CapacityX", skip_serializing_if = "Option::is_none")]
    pub capacity_x: Option<Float>,

    /// Load capacity in Y direction. Unit: kg.
    #[serde(rename = "@CapacityY", skip_serializing_if = "Option::is_none")]
    pub capacity_y: Option<Float>,

    /// Load capacity in Z direction. Unit: kg.
    #[serde(rename = "@CapacityZ", skip_serializing_if = "Option::is_none")]
    pub capacity_z: Option<Float>,

    /// Rotational capacity around X axis. Unit: Nm.
    #[serde(rename = "@CapacityXX", skip_serializing_if = "Option::is_none")]
    pub capacity_xx: Option<Float>,

    /// Rotational capacity around Y axis. Unit: Nm.
    #[serde(rename = "@CapacityYY", skip_serializing_if = "Option::is_none")]
    pub capacity_yy: Option<Float>,

    /// Rotational capacity around Z axis. Unit: Nm.
    #[serde(rename = "@CapacityZZ", skip_serializing_if = "Option::is_none")]
    pub capacity_zz: Option<Float>,

    /// Resistance in X direction. Unit: N/mm.
    #[serde(rename = "@ResistanceX", skip_serializing_if = "Option::is_none")]
    pub resistance_x: Option<Float>,

    /// Resistance in Y direction. Unit: N/mm.
    #[serde(rename = "@ResistanceY", skip_serializing_if = "Option::is_none")]
    pub resistance_y: Option<Float>,

    /// Resistance in Z direction. Unit: N/mm.
    #[serde(rename = "@ResistanceZ", skip_serializing_if = "Option::is_none")]
    pub resistance_z: Option<Float>,

    /// Rotational resistance around X axis. Unit: Nm/degree.
    #[serde(rename = "@ResistanceXX", skip_serializing_if = "Option::is_none")]
    pub resistance_xx: Option<Float>,

    /// Rotational resistance around Y axis. Unit: Nm/degree.
    #[serde(rename = "@ResistanceYY", skip_serializing_if = "Option::is_none")]
    pub resistance_yy: Option<Float>,

    /// Rotational resistance around Z axis. Unit: Nm/degree.
    #[serde(rename = "@ResistanceZZ", skip_serializing_if = "Option::is_none")]
    pub resistance_zz: Option<Float>,

    #[serde(rename = "$value", default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Geometry>,
}

/// Laser geometry — describes a laser light source.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct Laser {
    #[serde(rename = "@Name", skip_serializing_if = "Option::is_none")]
    pub name: Option<Name>,

    #[serde(rename = "@Model", skip_serializing_if = "Option::is_none")]
    pub model: Option<Name>,

    #[serde(rename = "@Position", default)]
    pub position: Matrix,

    /// `"RGB"` or `"SingleWaveLength"`. Default: `"RGB"`.
    #[serde(rename = "@ColorType", skip_serializing_if = "Option::is_none")]
    pub color_type: Option<String>,

    /// Wavelength; required when `color_type` is `"SingleWaveLength"`. Unit: nm.
    #[serde(rename = "@Color", skip_serializing_if = "Option::is_none")]
    pub color: Option<Float>,

    /// Output strength. Unit: Watt.
    #[serde(rename = "@OutputStrength", skip_serializing_if = "Option::is_none")]
    pub output_strength: Option<Float>,

    /// Optional link to an emitter group in `PhysicalDescriptions`.
    #[serde(rename = "@Emitter", skip_serializing_if = "Option::is_none")]
    pub emitter: Option<Node>,

    /// Beam diameter at exit aperture. Unit: m.
    #[serde(rename = "@BeamDiameter", skip_serializing_if = "Option::is_none")]
    pub beam_diameter: Option<Float>,

    /// Supported laser protocols.
    #[serde(rename = "Protocol", default, skip_serializing_if = "Vec::is_empty")]
    pub protocols: Vec<LaserProtocol>,

    /// Minimum beam divergence. Unit: mrad.
    #[serde(rename = "@BeamDivergenceMin", skip_serializing_if = "Option::is_none")]
    pub beam_divergence_min: Option<Float>,

    /// Maximum beam divergence. Unit: mrad.
    #[serde(rename = "@BeamDivergenceMax", skip_serializing_if = "Option::is_none")]
    pub beam_divergence_max: Option<Float>,

    /// Total scan angle (pan). Unit: degree.
    #[serde(rename = "@ScanAnglePan", skip_serializing_if = "Option::is_none")]
    pub scan_angle_pan: Option<Float>,

    /// Total scan angle (tilt). Unit: degree.
    #[serde(rename = "@ScanAngleTilt", skip_serializing_if = "Option::is_none")]
    pub scan_angle_tilt: Option<Float>,

    /// Scan speed. Unit: kilo-points per second.
    #[serde(rename = "@ScanSpeed", skip_serializing_if = "Option::is_none")]
    pub scan_speed: Option<Float>,

    #[serde(rename = "$value", default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Geometry>,
}

/// A protocol supported by a laser geometry.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LaserProtocol {
    /// Name of the protocol.
    #[serde(rename = "@Name")]
    pub name: String,
}

/// A break definition within a geometry reference — specifies DMX offset for
/// a referenced geometry's DMX channels.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GeometryBreak {
    /// DMX offset for the corresponding DMX channel.
    #[serde(rename = "@DMXOffset", default = "default_dmx_offset")]
    pub dmx_offset: DmxAddress,

    /// Number of the DMX break for which the offset is given.
    #[serde(rename = "@DMXBreak", default = "default_dmx_break_number")]
    pub dmx_break: Uint,
}

fn default_dmx_offset() -> DmxAddress {
    DmxAddress::new(1)
}
fn default_dmx_break_number() -> Uint {
    Uint(1)
}

/// A pin patch — describes how wiring object pins are connected.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PinPatch {
    /// Link to the wiring object connected through this pin patch.
    #[serde(rename = "@ToWiringObject")]
    pub to_wiring_object: Node,

    /// Pin number used by the parent wiring object.
    #[serde(rename = "@FromPin", default)]
    pub from_pin: Int,

    /// Pin number used by the targeted wiring object.
    #[serde(rename = "@ToPin", default)]
    pub to_pin: Int,
}

/// Wiring object geometry — electrical connector or wiring component.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct WiringObject {
    #[serde(rename = "@Name", skip_serializing_if = "Option::is_none")]
    pub name: Option<Name>,

    #[serde(rename = "@Model", skip_serializing_if = "Option::is_none")]
    pub model: Option<Name>,

    #[serde(rename = "@Position", default)]
    pub position: Matrix,

    /// Connector type name (e.g. `"XLR5"`, `"PowerCON"`, …).
    #[serde(rename = "@ConnectorType", skip_serializing_if = "Option::is_none")]
    pub connector_type: Option<Name>,

    /// Role of this connector: `"Input"`, `"Output"`, `"PowerSource"`, `"Consumer"`,
    /// `"Fuse"`, `"NetworkProvider"`, `"NetworkInput"`, `"NetworkOutput"`, `"NetworkInOut"`.
    #[serde(rename = "@ComponentType", skip_serializing_if = "Option::is_none")]
    pub component_type: Option<String>,

    /// Signal protocol identifier (e.g. `"DMX512"`, `"AES3"`, …).
    #[serde(rename = "@SignalType", skip_serializing_if = "Option::is_none")]
    pub signal_type: Option<String>,

    /// Number of pins on the connector.
    #[serde(rename = "@PinCount", skip_serializing_if = "Option::is_none")]
    pub pin_count: Option<Int>,

    /// Electrical payload (apparent power). Unit: VA.
    #[serde(rename = "@ElectricalPayLoad", skip_serializing_if = "Option::is_none")]
    pub electrical_payload: Option<Float>,

    /// Maximum voltage. Unit: V.
    #[serde(rename = "@VoltageRangeMax", skip_serializing_if = "Option::is_none")]
    pub voltage_range_max: Option<Float>,

    /// Minimum voltage. Unit: V.
    #[serde(rename = "@VoltageRangeMin", skip_serializing_if = "Option::is_none")]
    pub voltage_range_min: Option<Float>,

    /// Maximum frequency. Unit: Hz.
    #[serde(rename = "@FrequencyRangeMax", skip_serializing_if = "Option::is_none")]
    pub frequency_range_max: Option<Float>,

    /// Minimum frequency. Unit: Hz.
    #[serde(rename = "@FrequencyRangeMin", skip_serializing_if = "Option::is_none")]
    pub frequency_range_min: Option<Float>,

    /// Maximum payload. Unit: VA.
    #[serde(rename = "@MaxPayLoad", skip_serializing_if = "Option::is_none")]
    pub max_payload: Option<Float>,

    /// Operating voltage. Unit: V.
    #[serde(rename = "@Voltage", skip_serializing_if = "Option::is_none")]
    pub voltage: Option<Float>,

    /// Signal layer index for multi-layer cables.
    #[serde(rename = "@SignalLayer", skip_serializing_if = "Option::is_none")]
    pub signal_layer: Option<Int>,

    /// Power factor (cos φ).
    #[serde(rename = "@CosPhi", skip_serializing_if = "Option::is_none")]
    pub cos_phi: Option<Float>,

    /// Fuse current rating. Unit: A.
    #[serde(rename = "@FuseCurrent", skip_serializing_if = "Option::is_none")]
    pub fuse_current: Option<Float>,

    /// Fuse characteristic: `"B"`, `"C"`, `"D"`, `"K"`, or `"Z"`.
    #[serde(rename = "@FuseRating", skip_serializing_if = "Option::is_none")]
    pub fuse_rating: Option<String>,

    /// Physical orientation of the connector: `"Left"`, `"Right"`, `"Top"`, `"Bottom"`.
    #[serde(rename = "@Orientation", skip_serializing_if = "Option::is_none")]
    pub orientation: Option<String>,

    /// Wire group identifier for cable routing.
    #[serde(rename = "@WireGroup", skip_serializing_if = "Option::is_none")]
    pub wire_group: Option<String>,

    /// Pin patch connections to other wiring objects.
    #[serde(rename = "PinPatch", default, skip_serializing_if = "Vec::is_empty")]
    pub pin_patches: Vec<PinPatch>,

    #[serde(rename = "$value", default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<Geometry>,
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gdtf_model::basic_types::{BeamType, Float, Int, LampType};
    use quick_xml::{de::from_str, se::to_string};
    use serde::Deserialize;

    fn roundtrip<T>(xml: &str) -> T
    where
        T: serde::de::DeserializeOwned + serde::Serialize + std::fmt::Debug + PartialEq,
    {
        let a: T = from_str(xml).expect("xml -> struct failed");
        let xml2 = to_string(&a).expect("struct -> xml failed");
        let b: T = from_str(&xml2).expect("xml2 -> struct failed");
        assert_eq!(a, b, "roundtrip struct mismatch.\nxml2={xml2}");
        b
    }

    /// Confirms that quick-xml `$value` + Vec<enum> works WITHOUT flatten.
    #[test]
    fn dollar_value_without_flatten_captures_children() {
        #[derive(Debug, Deserialize, PartialEq)]
        struct Container {
            #[serde(rename = "@Name")]
            name: String,
            #[serde(rename = "$value", default)]
            items: Vec<Item>,
        }
        #[derive(Debug, Deserialize, PartialEq)]
        enum Item {
            #[serde(rename = "A")]
            A {
                #[serde(rename = "@x")]
                x: String,
            },
            #[serde(rename = "B")]
            B {
                #[serde(rename = "@y")]
                y: String,
            },
        }
        let xml = r#"<Container Name="root"><A x="foo"/><B y="bar"/></Container>"#;
        let c: Container = from_str(xml).expect("parse failed");
        assert_eq!(c.name, "root");
        assert_eq!(c.items.len(), 2);
    }

    #[test]
    fn parses_simple_geometry() {
        let xml = r#"
<Geometries>
  <Geometry Name="Base" Model="base" Position="{1,0,0,0}{0,1,0,0}{0,0,1,0}{0,0,0,1}"/>
</Geometries>
"#;
        let g: Geometries = from_str(xml).expect("parse failed");
        assert_eq!(g.items.len(), 1);

        match &g.items[0] {
            Geometry::Generic(node) => {
                assert_eq!(
                    node.name.as_ref().map(|n| n.to_string()),
                    Some("Base".to_string())
                );
                assert_eq!(
                    node.model.as_ref().map(|n| n.to_string()),
                    Some("base".to_string())
                );
                assert!(node.children.is_empty());
            }
            _ => panic!("expected Geometry::Generic"),
        }
    }

    #[test]
    fn parses_recursive_tree() {
        let xml = r#"
<Geometries>
  <Geometry Name="Body" Model="body" Position="{1,0,0,0}{0,1,0,0}{0,0,1,0}{0,0,0,1}">
    <Axis Name="Yoke" Model="yoke" Position="{1,0,0,0}{0,1,0,0}{0,0,1,0}{0,0,0,1}">
      <Beam Name="Beam" Model="beam" Position="{1,0,0,0}{0,1,0,0}{0,0,1,0}{0,0,0,1}" LampType="LED" LuminousFlux="10000"/>
    </Axis>
  </Geometry>
</Geometries>
"#;
        let g: Geometries = from_str(xml).expect("parse failed");
        assert_eq!(g.items.len(), 1);

        let body = match &g.items[0] {
            Geometry::Generic(n) => n,
            _ => panic!("root should be <Geometry>"),
        };
        assert_eq!(body.children.len(), 1);

        let yoke = match &body.children[0] {
            Geometry::Axis(n) => n,
            _ => panic!("child should be <Axis>"),
        };
        assert_eq!(yoke.children.len(), 1);

        let beam = match &yoke.children[0] {
            Geometry::Beam(n) => n,
            _ => panic!("grandchild should be <Beam>"),
        };

        assert_eq!(
            beam.name.as_ref().map(|n| n.to_string()),
            Some("Beam".to_string())
        );
        assert_eq!(beam.lamp_type, LampType::LED);
        assert_eq!(beam.luminous_flux, Float(10000.0));
    }

    #[test]
    fn geometry_roundtrip_is_stable() {
        let xml = r#"
<Geometries>
  <Geometry Name="Body" Model="body" Position="{1,0,0,0}{0,1,0,0}{0,0,1,0}{0,0,0,1}">
    <Axis Name="Yoke" Model="yoke" Position="{1,0,0,0}{0,1,0,0}{0,0,1,0}{0,0,0,1}">
      <Beam Name="Beam" Model="beam" Position="{1,0,0,0}{0,1,0,0}{0,0,1,0}{0,0,0,1}" LampType="LED" LuminousFlux="10000"/>
    </Axis>
  </Geometry>
</Geometries>
"#;
        let _g: Geometries = roundtrip(xml);
    }

    #[test]
    fn parses_full_beam_attributes() {
        let xml = r#"
<Beam
    Name="MainBeam"
    Model="beam"
    Position="{1,0,0,0}{0,1,0,0}{0,0,1,0}{0,0,0,1}"
    LampType="LED"
    PowerConsumption="300.0"
    LuminousFlux="7000.0"
    ColorTemperature="2900.0"
    BeamAngle="50.0"
    FieldAngle="87.0"
    ThrowRatio="1.0"
    RectangleRatio="1.7777"
    BeamRadius="0.055"
    BeamType="Wash"
    ColorRenderingIndex="90"
/>
"#;
        let beam: Beam = from_str(xml).expect("parse failed");
        assert_eq!(beam.lamp_type, LampType::LED);
        assert_eq!(beam.power_consumption, Float(300.0));
        assert_eq!(beam.throw_ratio, Float(1.0));
        assert_eq!(beam.rectangle_ratio, Float(1.7777));
        assert_eq!(beam.beam_radius, Float(0.055));
        assert_eq!(beam.beam_type, BeamType::Wash);
        assert_eq!(beam.color_rendering_index, Uint(90));
    }

    #[test]
    fn parses_display_texture() {
        let xml = r#"
<Display Name="Screen" Model="screen" Position="{1,0,0,0}{0,1,0,0}{0,0,1,0}{0,0,0,1}" Texture="screen_tex"/>
"#;
        let display: Display = from_str(xml).expect("parse failed");
        assert!(display.texture.is_some());
    }

    #[test]
    fn parses_geometry_reference() {
        let xml = r#"
<GeometryReference Name="Pixel1" Position="{1,0,0,0}{0,1,0,0}{0,0,1,0}{0,0,0,1}" Geometry="PixelTemplate"/>
"#;
        let gr: GeometryReference = from_str(xml).expect("parse failed");
        assert_eq!(
            gr.geometry.as_ref().map(|n| n.to_string()),
            Some("PixelTemplate".to_string())
        );
    }

    #[test]
    fn parses_inventory_count() {
        let xml = r#"
<Inventory Name="Truss" Model="truss" Position="{1,0,0,0}{0,1,0,0}{0,0,1,0}{0,0,0,1}" Count="12"/>
"#;
        let inv: Inventory = from_str(xml).expect("parse failed");
        assert_eq!(inv.count, Some(Int(12)));
    }

    #[test]
    fn parses_wiring_object() {
        let xml = r#"
<WiringObject
    Name="DMXInput"
    Position="{1,0,0,0}{0,1,0,0}{0,0,1,0}{0,0,0,1}"
    ConnectorType="XLR5"
    ComponentType="Input"
    SignalType="DMX512"
    PinCount="5"
/>
"#;
        let wo: WiringObject = from_str(xml).expect("parse failed");
        assert_eq!(
            wo.connector_type.as_ref().map(|n| n.to_string()),
            Some("XLR5".to_string())
        );
        assert_eq!(wo.component_type.as_deref(), Some("Input"));
        assert_eq!(wo.signal_type.as_deref(), Some("DMX512"));
        assert_eq!(wo.pin_count, Some(Int(5)));
    }

    #[test]
    fn parses_laser_specific() {
        let xml = r#"
<Laser
    Name="GreenLaser"
    Position="{1,0,0,0}{0,1,0,0}{0,0,1,0}{0,0,0,1}"
    ColorType="SingleWaveLength"
    Color="532.0"
    OutputStrength="1.5"
    ScanAnglePan="60.0"
    ScanAngleTilt="40.0"
/>
"#;
        let laser: Laser = from_str(xml).expect("parse failed");
        assert_eq!(laser.color_type.as_deref(), Some("SingleWaveLength"));
        assert_eq!(laser.color, Some(Float(532.0)));
        assert_eq!(laser.output_strength, Some(Float(1.5)));
        assert_eq!(laser.scan_angle_pan, Some(Float(60.0)));
    }

    #[test]
    fn parses_structure_specific() {
        let xml = r#"
<Structure
    Name="MainTruss"
    Position="{1,0,0,0}{0,1,0,0}{0,0,1,0}{0,0,0,1}"
    LinkedGeometry="TrussEnd"
    StructureType="CenterLineBased"
    CrossSectionType="TrussFramework"
/>
"#;
        let s: Structure = from_str(xml).expect("parse failed");
        assert_eq!(
            s.linked_geometry.as_ref().map(|n| n.to_string()),
            Some("TrussEnd".to_string())
        );
        assert_eq!(s.structure_type.as_deref(), Some("CenterLineBased"));
    }

    #[test]
    fn parses_geometry_break() {
        let xml = r#"
<GeometryReference
    Name="Pixel1"
    Position="{1,0,0,0}{0,1,0,0}{0,0,1,0}{0,0,0,1}"
    Geometry="PixelTemplate"
>
    <Break DMXOffset="1" DMXBreak="1"/>
    <Break DMXOffset="2.1" DMXBreak="2"/>
</GeometryReference>
"#;
        let gr: GeometryReference = from_str(xml).expect("parse failed");
        assert_eq!(gr.breaks.len(), 2);
        assert_eq!(gr.breaks[0].dmx_offset.address, 1);
        assert_eq!(gr.breaks[1].dmx_offset.universe, 2);
        assert_eq!(gr.breaks[1].dmx_offset.address, 1);
    }

    #[test]
    fn parses_wiring_object_pin_patch() {
        let xml = r#"
<WiringObject
    Name="DMXInput"
    Position="{1,0,0,0}{0,1,0,0}{0,0,1,0}{0,0,0,1}"
    ConnectorType="XLR5"
    ComponentType="Input"
>
    <PinPatch ToWiringObject="PowerIn" FromPin="1" ToPin="1"/>
    <PinPatch ToWiringObject="PowerIn" FromPin="2" ToPin="2"/>
</WiringObject>
"#;
        let wo: WiringObject = from_str(xml).expect("parse failed");
        assert_eq!(wo.pin_patches.len(), 2);
        assert_eq!(wo.pin_patches[0].from_pin, Int(1));
        assert_eq!(wo.pin_patches[0].from_pin, Int(1));
        assert_eq!(wo.pin_patches[0].to_wiring_object.as_str(), "PowerIn");
    }

    #[test]
    fn parses_laser_protocols() {
        let xml = r#"
<Laser
    Name="GreenLaser"
    Position="{1,0,0,0}{0,1,0,0}{0,0,1,0}{0,0,0,1}"
    ColorType="SingleWaveLength"
    Color="532.0"
>
    <Protocol Name="ILDA"/>
    <Protocol Name="EtherDream"/>
</Laser>
"#;
        let laser: Laser = from_str(xml).expect("parse failed");
        assert_eq!(laser.protocols.len(), 2);
        assert_eq!(laser.protocols[0].name, "ILDA");
        assert_eq!(laser.protocols[1].name, "EtherDream");
    }

    #[test]
    fn parses_support_with_rope_offset() {
        let xml = r#"
<Support
    Name="HangingRope"
    Position="{1,0,0,0}{0,1,0,0}{0,0,1,0}{0,0,0,1}"
    SupportType="Rope"
    RopeOffset="{0.0,0.0,2.0}"
/>
"#;
        let s: Support = from_str(xml).expect("parse failed");
        assert_eq!(s.support_type.as_deref(), Some("Rope"));
        let offset = s.rope_offset.unwrap();
        assert_eq!(offset.x, Float(0.0));
        assert_eq!(offset.y, Float(0.0));
        assert_eq!(offset.z, Float(2.0));
    }

    #[test]
    fn parses_support_specific() {
        let xml = r#"
<Support
    Name="GroundRig"
    Position="{1,0,0,0}{0,1,0,0}{0,0,1,0}{0,0,0,1}"
    SupportType="GroundSupport"
    CapacityZ="5000.0"
    ResistanceZ="100.0"
/>
"#;
        let s: Support = from_str(xml).expect("parse failed");
        assert_eq!(s.support_type.as_deref(), Some("GroundSupport"));
        assert_eq!(s.capacity_z, Some(Float(5000.0)));
        assert_eq!(s.resistance_z, Some(Float(100.0)));
    }
}
