//! Core data model types for the GDTF specification.
//!
//! [`basic_types`] holds scalar wrappers (e.g. `Float`, `Name`, `Matrix`),
//! [`types`] holds the main GDTF XML section types (e.g. `FixtureType`, `Geometries`),
//! [`gdtf`] holds the root [`Gdtf`](gdtf::Gdtf) struct, and
//! [`resources`] holds the runtime resource store.

pub mod basic_types;
pub mod gdtf;
pub mod resources;
pub mod types;
