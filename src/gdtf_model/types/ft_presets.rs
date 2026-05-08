use serde::{Deserialize, Serialize};

/// Collection of fixture type presets.
/// Note: The content of FTPreset has not yet been defined in the GDTF 1.2 spec.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct FtPresets {
    // FTPreset is not yet defined in GDTF 1.2; this is a placeholder.
    // Any children are ignored during parsing.
}

#[cfg(test)]
mod tests {
    use super::*;
    use quick_xml::de::from_str;

    #[test]
    fn parse_empty_ft_presets() {
        let xml = "<FTPresets/>";
        let presets: FtPresets = from_str(xml).expect("parse failed");
        let _ = presets; // just ensure it parses
    }
}
