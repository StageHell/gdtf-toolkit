//! # gdtf-toolkit
//!
//! A Rust parser for the **General Device Type Format** (GDTF) v1.2 specification.
//!
//! GDTF is an XML-based open standard for describing moving lights and other
//! entertainment fixtures.  A `.gdtf` file is a ZIP archive that contains a
//! `description.xml` at its root.
//!
//! ## Quick start
//!
//! ### From a `.gdtf` file on disk
//!
//! ```no_run
//! use std::path::Path;
//! use gdtf_toolkit::parse_gdtf_file;
//!
//! let gdtf = parse_gdtf_file(Path::new("MyFixture.gdtf")).unwrap();
//! println!("{}", gdtf.fixture_type.name);
//! ```
//!
//! ### From raw XML bytes
//!
//! ```no_run
//! use gdtf_toolkit::parse_gdtf_from_xml;
//!
//! let xml = std::fs::read("description.xml").unwrap();
//! let gdtf = parse_gdtf_from_xml(&xml).unwrap();
//! println!("{}", gdtf.fixture_type.manufacturer);
//! ```
//!
//! ## Crate layout
//!
//! | Module | Contents |
//! |--------|----------|
//! | *(crate root)* | [`parse_gdtf_file`], [`parse_gdtf_from_xml`], [`Gdtf`] |
//! | [`gdtf_model::types`] | [`gdtf_model::types::FixtureType`] and every child section (geometries, wheels, DMX modes, …) |
//! | [`gdtf_model::basic_types`] | Scalar value types used throughout the model (`Float`, `Name`, `Matrix`, …) |
//!
//! ## Data model overview
//!
//! ```text
//! Gdtf
//! └── FixtureType
//!     ├── AttributeDefinitions   – feature groups & DMX attribute definitions
//!     ├── Wheels                 – colour/gobo/animation wheels
//!     ├── PhysicalDescriptions   – emitters, CRI, connectors, DMX profiles
//!     ├── Models                 – 3-D model file references
//!     ├── Geometries             – recursive geometry tree (body/yoke/beam/…)
//!     ├── DMXModes               – DMX channel & function mappings
//!     ├── Revisions              – change history
//!     ├── FTPresets              – factory presets (reserved for future use)
//!     └── Protocols              – RDM / Art-Net / sACN / OSC / CITP settings
//! ```

pub mod gdtf_model;
mod gdtf_zip;
mod xml_parser;

use std::path::Path;

pub use gdtf_model::gdtf::Gdtf;
pub use xml_parser::parse_gdtf_from_xml;

/// Parse a `.gdtf` file (ZIP archive) and return the fully parsed [`Gdtf`] struct.
///
/// A `.gdtf` file is a ZIP archive whose root entry is `description.xml`.
/// This function extracts that entry and delegates to [`parse_gdtf_from_xml`].
///
/// # Errors
///
/// Returns an error if:
/// - the file cannot be opened or read,
/// - the archive does not contain `description.xml`, or
/// - the XML is malformed or does not conform to the GDTF v1.2 schema.
///
/// # Example
///
/// ```no_run
/// use std::path::Path;
/// use gdtf_toolkit::parse_gdtf_file;
///
/// let gdtf = parse_gdtf_file(Path::new("Robe_Robin_100.gdtf")).unwrap();
/// println!("Manufacturer: {}", gdtf.fixture_type.manufacturer);
/// println!("Name:         {}", gdtf.fixture_type.name);
/// ```
pub fn parse_gdtf_file(path: &Path) -> Result<Gdtf, Box<dyn std::error::Error>> {
    let xml = gdtf_zip::read_gdtf_description(path)?;
    parse_gdtf_from_xml(xml.as_bytes())
}
