use serde::{Deserialize, Serialize};

/// A resource file reference (file name without extension or subfolder), per GDTF.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Resource(String);
