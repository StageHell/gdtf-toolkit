//! High-level GDTF data model types.
//!
//! Each module corresponds to a top-level section of the `<FixtureType>` element
//! defined in the GDTF v1.2 specification.

pub mod attribute_definitions;
pub mod dmx_modes;
pub mod fixture_type;
pub mod ft_presets;
pub mod geometries;
pub mod models;
pub mod physical_descriptions;
pub mod protocols;
pub mod revisions;
pub mod version;
pub mod wheels;

pub use attribute_definitions::AttributeDefinitions;
pub use dmx_modes::DmxModes;
pub use fixture_type::FixtureType;
pub use ft_presets::FtPresets;
pub use geometries::Geometries;
pub use models::Models;
pub use physical_descriptions::PhysicalDescriptions;
pub use protocols::Protocols;
pub use revisions::Revisions;
pub use version::Version;
pub use wheels::Wheels;
