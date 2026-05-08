//! Scalar and composite value types used throughout the GDTF data model.
//!
//! These types mirror the primitive types defined in the GDTF v1.2 specification.
//! All types implement [`serde::Serialize`] and [`serde::Deserialize`] using
//! string-based representations compatible with [`quick_xml`]'s attribute parsing.
//!
//! | Type | XML format | Notes |
//! |------|-----------|-------|
//! | [`Float`] | `"3.14"` | Wraps `f32`; accepts both integer and decimal strings |
//! | [`Int`] | `"-42"` | Wraps `i32` |
//! | [`Uint`] | `"255"` | Wraps `u32` |
//! | [`Name`] | `"MyName"` | Non-empty identifier string |
//! | [`Node`] | `"Group.Child"` | Dot-separated path to a named node |
//! | [`Matrix`] | `"{1,0,0,0}{0,1,0,0}{0,0,1,0}{0,0,0,1}"` | 4×4 column-major matrix |
//! | [`Rotation`] | `"{1,0,0}{0,1,0}{0,0,1}"` | 3×3 rotation matrix |
//! | [`ColorCie`] | `"0.3127,0.3290,100.0"` | CIE 1931 xyY |
//! | [`Coordinate`] | `"0.5,1.0"` | 2-D point used by `AnimationSystem` |
//! | [`DmxValue`] | `"128/1"`, `"None"` | DMX channel value with byte depth |
//! | [`Hex`] | `"0x1A2B"` | Hexadecimal integer (RDM device IDs) |

pub mod beam_type;
pub mod ces;
pub mod color;
pub mod coordinate;
pub mod dmx_address;
pub mod dmx_value;
pub mod float;
pub mod have_children;
pub mod hex;
pub mod int;
pub mod interpolation;
pub mod lamp_type;
pub mod matrix;
pub mod mode;
pub mod name;
pub mod node;
pub mod physical_unit;
pub mod primitve_type;
pub mod resource;
pub mod rotation;
pub mod subphysical_unit;
pub mod uint;
pub mod vector3;

pub use beam_type::BeamType;
pub use ces::Ces;
pub use color::ColorCie;
pub use coordinate::Coordinate;
pub use dmx_address::DmxAddress;
pub use dmx_value::DmxValue;
pub use float::Float;
pub use have_children::CanHaveChildren;
pub use hex::Hex;
pub use int::Int;
pub use interpolation::Interpolation;
pub use lamp_type::LampType;
pub use matrix::Matrix;
pub use mode::Mode;
pub use name::Name;
pub use name::sanitize_name;
pub use node::Node;
pub use physical_unit::PhysicalUnit;
pub use primitve_type::PrimitiveType;
pub use resource::Resource;
pub use rotation::Rotation;
pub use subphysical_unit::SubphysicalUnit;
pub use uint::Uint;
pub use vector3::Vector3;
