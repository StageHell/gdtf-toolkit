use serde::{Deserialize, Serialize};

use crate::gdtf_model::basic_types::{ColorCie, Name, Node, PhysicalUnit, SubphysicalUnit};

/// Root container for the `<AttributeDefinitions>` section of a GDTF fixture type.
///
/// Holds activation groups, feature groups, and attribute definitions.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct AttributeDefinitions {
    #[serde(rename = "ActivationGroups")]
    activation_groups: Option<ActivationGroups>,
    #[serde(rename = "FeatureGroups")]
    feature_groups: FeatureGroups,
    #[serde(rename = "Attributes")]
    attributes: Attributes,
}

/// Container for `<Attributes>` — the list of DMX attribute definitions.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Attributes {
    #[serde(rename = "Attribute", default)]
    pub feature_groups: Vec<Attribute>,
}

/// A single DMX attribute definition (e.g. `"Dimmer"`, `"Pan"`, `"ColorAdd_R"`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Attribute {
    #[serde(rename = "@Name", default)]
    pub name: Name,
    #[serde(rename = "@Pretty", default)]
    pub pretty: String,
    #[serde(rename = "@ActivationGroup", default)]
    pub activation_group: Option<Node>,
    #[serde(rename = "@Feature", default)]
    pub feature: Option<Node>,
    #[serde(rename = "@MainAttribute", default)]
    pub main_attribute: Option<Node>,
    #[serde(rename = "@PhysicalUnit", default)]
    pub physical_unit: PhysicalUnit,
    #[serde(rename = "@Color", default)]
    pub color: Option<ColorCie>,
    #[serde(rename = "SubPhysicalUnit")]
    pub subphysical_unit: Option<Vec<SubphysicalUnit>>,
}

/// Container for `<FeatureGroups>` — the list of feature groups and their features.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FeatureGroups {
    #[serde(rename = "FeatureGroup", default)]
    pub feature_groups: Vec<FeatureGroup>,
}

/// A feature group grouping related attributes (e.g. `"Color"`, `"Position"`, `"Beam"`).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FeatureGroup {
    #[serde(rename = "@Name", default)]
    pub name: Name,
    #[serde(rename = "@Pretty", default)]
    pub pretty: String,
    #[serde(rename = "Feature", default)]
    pub feature: Vec<Feature>,
}

/// A single feature within a feature group.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Feature {
    #[serde(rename = "@Name", default)]
    pub name: Name,
}

/// Container for `<ActivationGroups>` — the list of activation groups.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ActivationGroups {
    #[serde(rename = "ActivationGroup", default)]
    pub groups: Vec<ActivationGroup>,
}

/// A single activation group that can activate or deactivate a set of attributes.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ActivationGroup {
    #[serde(rename = "@Name")]
    pub name: Name,
}
