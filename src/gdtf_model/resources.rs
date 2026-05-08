use std::collections::HashMap;
use std::sync::Arc;

/// A runtime store for GDTF resource files extracted from the ZIP archive.
///
/// Resources are named binary blobs (e.g. 3D models, fixture thumbnails) referenced
/// by the `Resource` type in the GDTF XML model.
#[derive(Clone, Debug, Default)]
pub struct ResourceStore {
    /// Maps resource names to their entries.
    pub by_name: HashMap<String, ResourceEntry>,
}

/// A single resource entry with its name, raw bytes, and optional MIME type.
#[derive(Clone, Debug)]
pub struct ResourceEntry {
    /// The name of the resource (matching the `Resource` value in the XML).
    pub name: String,
    /// The raw byte content of the resource.
    pub bytes: Arc<[u8]>,
    /// Optional MIME type of the resource.
    pub mime: Option<String>,
}
