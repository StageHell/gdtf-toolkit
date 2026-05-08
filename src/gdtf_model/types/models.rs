use crate::gdtf_model::basic_types::{Float, Name, PrimitiveType, Resource};
use serde::{Deserialize, Serialize};
/// Container for `<Models>` — the list of 3D model definitions in a GDTF fixture type.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Models {
    #[serde(rename = "Model")]
    models: Vec<Model>,
}

/// Type describing a 3D model and its basic physical/meta properties.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Model {
    /// The unique name of the model
    #[serde(rename = "@Name")]
    pub name: Name,

    /// Length in meters. Default: 0
    #[serde(rename = "@Length", default = "zero_float")]
    pub length: Float,

    /// Width in meters. Default: 0
    #[serde(rename = "@Width", default = "zero_float")]
    pub width: Float,

    /// Height in meters. Default: 0
    #[serde(rename = "@Height", default = "zero_float")]
    pub height: Float,

    /// Type of 3D primitive. Default: Undefined
    #[serde(rename = "@PrimitiveType", default)]
    pub primitive_type: PrimitiveType,

    /// Optional resource reference (file name without extension/subfolder)
    #[serde(rename = "@File")]
    pub file: Option<Resource>,

    /// SVG offsets – unit depends on the SVG. Defaults: 0
    #[serde(rename = "@SVGOffsetX", default = "zero_float")]
    pub svg_offset_x: Float,

    #[serde(rename = "@SVGOffsetY", default = "zero_float")]
    pub svg_offset_y: Float,

    #[serde(rename = "@SVGSideOffsetX", default = "zero_float")]
    pub svg_side_offset_x: Float,

    #[serde(rename = "@SVGSideOffsetY", default = "zero_float")]
    pub svg_side_offset_y: Float,

    #[serde(rename = "@SVGFrontOffsetX", default = "zero_float")]
    pub svg_front_offset_x: Float,

    #[serde(rename = "@SVGFrontOffsetY", default = "zero_float")]
    pub svg_front_offset_y: Float,
}
fn zero_float() -> Float {
    return Float(0.0);
}
