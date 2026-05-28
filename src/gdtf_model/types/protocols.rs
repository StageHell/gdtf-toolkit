use serde::{Deserialize, Serialize};

use crate::gdtf_model::basic_types::{Hex, Name, Uint};

/// Collection of supported protocols.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Protocols {
    /// RDM protocol information.
    #[serde(rename = "FTRDM")]
    pub rdm: Option<Rdm>,

    /// Art-Net protocol information.
    #[serde(rename = "Art-Net")]
    pub art_net: Option<ArtNet>,

    /// Streaming ACN protocol information.
    #[serde(rename = "sACN")]
    pub sacn: Option<SAcn>,

    /// PosiStageNet — not yet defined in GDTF 1.2.
    #[serde(rename = "PosiStageNet")]
    pub posi_stage_net: Option<PosiStageNet>,

    /// OpenSoundControl — intentionally left empty in GDTF 1.2.
    #[serde(rename = "OpenSoundControl")]
    pub open_sound_control: Option<OpenSoundControl>,

    /// CITP — not yet defined in GDTF 1.2.
    #[serde(rename = "CITP")]
    pub citp: Option<Citp>,
}

/// RDM (Remote Device Management) protocol information.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Rdm {
    /// Manufacturer ESTA ID (hex).
    #[serde(rename = "@ManufacturerID", default)]
    pub manufacturer_id: Hex,

    /// Unique device model ID (hex).
    #[serde(rename = "@DeviceModelID", default)]
    pub device_model_id: Hex,

    #[serde(rename = "SoftwareVersionID", default)]
    pub software_version_ids: Vec<SoftwareVersionId>,
}

/// A supported software version for RDM.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SoftwareVersionId {
    /// Software version ID (hex).
    #[serde(rename = "@Value")]
    pub value: Hex,

    #[serde(rename = "DMXPersonality", default)]
    pub dmx_personalities: Vec<DmxPersonality>,
}

/// Links a software version to a supported DMX mode.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DmxPersonality {
    /// Hex value of the DMX personality.
    #[serde(rename = "@Value")]
    pub value: Hex,

    /// Link to the DMX mode that can be used with this software version.
    #[serde(rename = "@DMXMode")]
    pub dmx_mode: Name,
}

/// Custom Art-Net value mapping entry.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ProtocolMap {
    #[serde(rename = "@Key")]
    pub key: Uint,

    #[serde(rename = "@Value")]
    pub value: Uint,
}

/// Art-Net protocol information.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct ArtNet {
    #[serde(rename = "Map", default)]
    pub maps: Vec<ProtocolMap>,
}

/// Streaming ACN protocol information.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct SAcn {
    #[serde(rename = "Map", default)]
    pub maps: Vec<ProtocolMap>,
}

/// PosiStageNet — placeholder (not yet defined in GDTF 1.2).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct PosiStageNet {}

/// OpenSoundControl — intentionally left empty in GDTF 1.2.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct OpenSoundControl {}

/// CITP — placeholder (not yet defined in GDTF 1.2).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Citp {}

#[cfg(test)]
mod tests {
    use super::*;
    use quick_xml::de::from_str;

    #[test]
    fn parse_rdm() {
        let xml = r#"
<Protocols>
  <FTRDM ManufacturerID="0x0820" DeviceModelID="0x0001">
    <SoftwareVersionID Value="0x0100">
      <DMXPersonality Value="0x01" DMXMode="Mode1"/>
      <DMXPersonality Value="0x02" DMXMode="Mode2"/>
    </SoftwareVersionID>
  </FTRDM>
</Protocols>
"#;
        let protocols: Protocols = from_str(xml).expect("parse failed");
        let rdm = protocols.rdm.as_ref().unwrap();
        assert_eq!(rdm.manufacturer_id, Hex(0x0820));
        assert_eq!(rdm.device_model_id, Hex(0x0001));
        assert_eq!(rdm.software_version_ids.len(), 1);
        assert_eq!(rdm.software_version_ids[0].dmx_personalities.len(), 2);
        assert_eq!(
            rdm.software_version_ids[0].dmx_personalities[0]
                .dmx_mode
                .to_string(),
            "Mode1"
        );
    }

    #[test]
    fn parse_art_net() {
        let xml = r#"
<Protocols>
  <Art-Net>
    <Map Key="0" Value="0"/>
    <Map Key="255" Value="255"/>
  </Art-Net>
</Protocols>
"#;
        let protocols: Protocols = from_str(xml).expect("parse failed");
        let art_net = protocols.art_net.as_ref().unwrap();
        assert_eq!(art_net.maps.len(), 2);
        assert_eq!(art_net.maps[0].key, Uint(0));
        assert_eq!(art_net.maps[1].value, Uint(255));
    }

    #[test]
    fn parse_empty_protocols() {
        let xml = "<Protocols/>";
        let protocols: Protocols = from_str(xml).expect("parse failed");
        assert!(protocols.rdm.is_none());
        assert!(protocols.art_net.is_none());
        assert!(protocols.sacn.is_none());
    }
}
