use crate::gdtf_model::types::{FixtureType, Version};
use serde::{Deserialize, Serialize};

/// Root of a parsed GDTF document.
///
/// A `Gdtf` value is obtained by calling [`parse_gdtf_file`](crate::parse_gdtf_file) or
/// [`parse_gdtf_from_xml`](crate::parse_gdtf_from_xml).  It maps directly to the
/// `<GDTF>` root element of `description.xml`.
///
/// # Example
///
/// ```no_run
/// use std::path::Path;
/// use gdtf_toolkit::parse_gdtf_file;
///
/// let gdtf = parse_gdtf_file(Path::new("fixture.gdtf")).unwrap();
///
/// // Top-level metadata
/// println!("GDTF version: {}", gdtf.data_version);
///
/// // Fixture identity
/// let ft = &gdtf.fixture_type;
/// println!("{} – {} ({})", ft.manufacturer, ft.name, ft.short_name);
///
/// // Walk the geometry tree
/// for geometry in &gdtf.fixture_type.geometries.items {
///     println!("  geometry: {:?}", geometry.name());
/// }
/// ```
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename = "GDTF")]
pub struct Gdtf {
    /// The single fixture type described by this file.
    #[serde(rename = "FixtureType")]
    pub fixture_type: FixtureType,

    /// GDTF specification version this file was authored against (e.g. `"1.2"`).
    #[serde(rename = "@DataVersion")]
    pub data_version: Version,
}
