use serde::{Deserialize, Serialize};
use serde::{Deserializer, de::Error as DeError};
use uuid::Uuid;

use crate::gdtf_model::types::{
    DmxModes, FtPresets, Geometries, Models, PhysicalDescriptions, Protocols, Revisions,
};
use crate::gdtf_model::{
    basic_types,
    types::{AttributeDefinitions, Wheels},
};

/// A single fixture type as defined in the GDTF `<FixtureType>` element.
///
/// This is the central record of a GDTF file.  Every other section hangs off
/// one of its fields.
///
/// # Optional sections
///
/// All sections except `attribute_definitions`, `geometries`, and `dmx_modes`
/// are `Option`al — they may be absent in minimal GDTF files.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct FixtureType {
    /// Short unique name for this fixture type (used as an identifier).
    #[serde(rename = "@Name")]
    pub name: basic_types::Name,

    /// Abbreviated display name (e.g. `"Robin 100"`).
    #[serde(rename = "@ShortName")]
    pub short_name: String,

    /// Full marketing name of the fixture.
    #[serde(rename = "@LongName")]
    pub long_name: String,

    /// Name of the manufacturer / brand.
    #[serde(rename = "@Manufacturer")]
    pub manufacturer: String,

    /// Free-text description of the fixture.
    #[serde(rename = "@Description")]
    pub description: String,

    /// Globally unique identifier for this fixture type (UUID v4).
    #[serde(rename = "@FixtureTypeID")]
    pub fixture_type_id: Uuid,

    /// Optional thumbnail image resource name (without extension).
    #[serde(rename = "@Thumbnail")]
    pub thumbnail: Option<basic_types::Resource>,

    /// Horizontal pixel offset of the thumbnail within its bounding box.
    #[serde(rename = "@ThumbnailOffsetX")]
    pub thumbnail_offset_x: Option<i32>,

    /// Vertical pixel offset of the thumbnail within its bounding box.
    #[serde(rename = "@ThumbnailOffsetY")]
    pub thumbnail_offset_y: Option<i32>,

    /// UUID of the fixture type this one is derived from, if any.
    #[serde(
        rename = "@RefFT",
        default,
        deserialize_with = "deserialize_option_uuid"
    )]
    pub ref_fid: Option<Uuid>,

    /// Whether the fixture can contain sub-fixtures (`"Yes"` / `"No"`).
    #[serde(rename = "@CanHaveChildren")]
    pub can_have_children: basic_types::CanHaveChildren,

    /// Feature groups and per-attribute DMX definitions.
    #[serde(rename = "AttributeDefinitions")]
    pub attribute_definitions: AttributeDefinitions,

    /// Physical and virtual wheels (colour, gobo, animation, …).
    #[serde(rename = "Wheels")]
    pub wheels: Option<Wheels>,

    /// Emitters, CRI data, DMX profiles, connectors, and properties.
    #[serde(rename = "PhysicalDescriptions")]
    pub physical_descriptions: Option<PhysicalDescriptions>,

    /// 3-D model file references.
    #[serde(rename = "Models")]
    pub models: Option<Models>,

    /// Recursive geometry tree describing the fixture's physical structure.
    #[serde(rename = "Geometries")]
    pub geometries: Geometries,

    /// DMX mode definitions (channels, functions, channel sets, macros, …).
    #[serde(rename = "DMXModes")]
    pub dmx_modes: DmxModes,

    /// Revision history entries.
    #[serde(rename = "Revisions")]
    pub revisions: Option<Revisions>,

    /// Factory presets (reserved for future GDTF versions; currently empty).
    #[serde(rename = "FTPresets")]
    pub ft_presets: Option<FtPresets>,

    /// Protocol-specific settings (RDM, Art-Net, sACN, OSC, CITP, …).
    #[serde(rename = "Protocols")]
    pub protocols: Option<Protocols>,
}

fn deserialize_option_uuid<'de, D>(deserializer: D) -> Result<Option<Uuid>, D::Error>
where
    D: Deserializer<'de>,
{
    let opt = Option::<String>::deserialize(deserializer)?;
    match opt {
        None => Ok(None),
        Some(s) if s.trim().is_empty() => Ok(None),
        Some(s) => Uuid::parse_str(&s).map(Some).map_err(DeError::custom),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gdtf_model::basic_types::CanHaveChildren;

    #[test]
    fn fixture_type_fields_are_accessible() {
        // Test that all public fields can be accessed
        let xml = r#"
<FixtureType
    Name="TestFixture"
    ShortName="TF"
    LongName="Test Fixture Long"
    Manufacturer="Acme"
    Description="A test fixture"
    FixtureTypeID="308EA87D-7164-42DE-8106-A6D273F57A51"
    CanHaveChildren="Yes"
>
  <AttributeDefinitions>
    <FeatureGroups>
      <FeatureGroup Name="Dimmer" Pretty="Dimmer">
        <Feature Name="Dimmer"/>
      </FeatureGroup>
    </FeatureGroups>
    <Attributes>
      <Attribute Name="Dimmer" Pretty="Dim" Feature="Dimmer.Dimmer" PhysicalUnit="None"/>
    </Attributes>
  </AttributeDefinitions>
  <Geometries/>
  <DMXModes/>
</FixtureType>
"#;
        let ft: FixtureType = quick_xml::de::from_str(xml).expect("parse failed");
        assert_eq!(ft.name.to_string(), "TestFixture");
        assert_eq!(ft.short_name, "TF");
        assert_eq!(ft.manufacturer, "Acme");
        assert_eq!(ft.can_have_children, CanHaveChildren::Yes);
        assert!(ft.wheels.is_none());
        assert!(ft.physical_descriptions.is_none());
        assert!(ft.models.is_none());
        assert!(ft.revisions.is_none());
        assert!(ft.protocols.is_none());
        assert_eq!(ft.dmx_modes.modes.len(), 0);
    }
}
