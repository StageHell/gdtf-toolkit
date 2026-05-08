use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error as DeError};

use crate::gdtf_model::basic_types::{DmxValue, Float, Int, Name, Node};

/// Collection of all DMX modes of the device.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct DmxModes {
    #[serde(rename = "DMXMode", default)]
    pub modes: Vec<DmxMode>,
}

/// A single DMX mode describing logical control of the device in a specific mode.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DmxMode {
    #[serde(rename = "@Name")]
    pub name: Name,

    #[serde(rename = "@Description", default)]
    pub description: String,

    /// Name of the first geometry in the device; only top-level geometries are allowed.
    #[serde(rename = "@Geometry")]
    pub geometry: Name,

    #[serde(rename = "DMXChannels")]
    pub dmx_channels: DmxChannels,

    #[serde(rename = "Relations", default)]
    pub relations: Relations,

    #[serde(rename = "FTMacros", default)]
    pub ft_macros: FtMacros,
}

/// Collection of all DMX channels used in a mode.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct DmxChannels {
    #[serde(rename = "DMXChannel", default)]
    pub channels: Vec<DmxChannel>,
}

/// The DMXBreak value: either an integer or the special "Overwrite" literal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DmxBreak {
    /// A numeric DMX break number (default: 1).
    Number(i32),
    /// Special value: means this number will be overwritten by a Geometry Reference.
    Overwrite,
}

impl Default for DmxBreak {
    fn default() -> Self {
        DmxBreak::Number(1)
    }
}

impl std::fmt::Display for DmxBreak {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DmxBreak::Number(n) => write!(f, "{n}"),
            DmxBreak::Overwrite => write!(f, "Overwrite"),
        }
    }
}

impl FromStr for DmxBreak {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        if s == "Overwrite" {
            Ok(DmxBreak::Overwrite)
        } else {
            s.parse::<i32>()
                .map(DmxBreak::Number)
                .map_err(|e| format!("Invalid DMXBreak '{s}': {e}"))
        }
    }
}

impl Serialize for DmxBreak {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for DmxBreak {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        DmxBreak::from_str(&s).map_err(DeError::custom)
    }
}

/// The Offset attribute: a comma-separated list of integers or the special value "None".
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum DmxChannelOffset {
    #[default]
    None,
    Addresses(Vec<i32>),
}

impl std::fmt::Display for DmxChannelOffset {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DmxChannelOffset::None => write!(f, "None"),
            DmxChannelOffset::Addresses(addrs) => {
                let s: Vec<String> = addrs.iter().map(|a| a.to_string()).collect();
                write!(f, "{}", s.join(","))
            }
        }
    }
}

impl FromStr for DmxChannelOffset {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let s = s.trim();
        if s == "None" {
            return Ok(DmxChannelOffset::None);
        }
        let addrs: Result<Vec<i32>, _> = s.split(',').map(|x| x.trim().parse::<i32>()).collect();
        addrs
            .map(DmxChannelOffset::Addresses)
            .map_err(|e| format!("Invalid Offset '{s}': {e}"))
    }
}

impl Serialize for DmxChannelOffset {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for DmxChannelOffset {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let s = String::deserialize(deserializer)?;
        DmxChannelOffset::from_str(&s).map_err(DeError::custom)
    }
}

/// A single DMX channel in a mode.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DmxChannel {
    #[serde(rename = "@DMXBreak", default)]
    pub dmx_break: DmxBreak,

    /// Relative addresses from highest to least significant byte.
    #[serde(rename = "@Offset", default)]
    pub offset: DmxChannelOffset,

    /// Link to the initial channel function (default: first channel function of first logical channel).
    #[serde(rename = "@InitialFunction", default)]
    pub initial_function: Option<Node>,

    /// Highlight value; "None" means no highlight.
    #[serde(rename = "@Highlight", default)]
    pub highlight: DmxValue,

    /// Name of the geometry this channel controls.
    #[serde(rename = "@Geometry")]
    pub geometry: Name,

    #[serde(rename = "LogicalChannel", default)]
    pub logical_channels: Vec<LogicalChannel>,
}

/// Logical channel — assigns a Fixture Type Attribute to a DMX channel.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct LogicalChannel {
    /// Link to the attribute.
    #[serde(rename = "@Attribute")]
    pub attribute: Node,

    /// Whether this channel snaps (no fade) between values.
    #[serde(rename = "@Snap", default = "default_snap")]
    pub snap: SnapEnum,

    /// Group control reaction: "None", "Grand", or "Group".
    #[serde(rename = "@Master", default = "default_master")]
    pub master: MasterEnum,

    /// Minimum fade time for moves-in-black. Unit: second.
    #[serde(rename = "@MibFade", default)]
    pub mib_fade: Float,

    /// Minimum fade time for DMX value changes. Unit: second.
    #[serde(rename = "@DMXChangeTimeLimit", default)]
    pub dmx_change_time_limit: Float,

    #[serde(rename = "ChannelFunction", default)]
    pub channel_functions: Vec<ChannelFunction>,
}

fn default_snap() -> SnapEnum {
    SnapEnum::No
}
fn default_master() -> MasterEnum {
    MasterEnum::None
}

/// Whether a channel function snaps (instant transition) or fades between values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum SnapEnum {
    #[default]
    No,
    Yes,
    On,
    Off,
}

/// Master/group control reaction for a logical channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MasterEnum {
    #[default]
    None,
    Grand,
    Group,
}

/// A channel function — defines the behavior of a DMX range within a logical channel.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChannelFunction {
    #[serde(rename = "@Name")]
    pub name: Name,

    /// Link to the attribute. Default: "NoFeature".
    #[serde(rename = "@Attribute", default)]
    pub attribute: Option<Node>,

    /// Manufacturer's original name of the attribute.
    #[serde(rename = "@OriginalAttribute", default)]
    pub original_attribute: String,

    /// Start DMX value for this function.
    #[serde(rename = "@DMXFrom", default)]
    pub dmx_from: DmxValue,

    /// Default DMX value when activated.
    #[serde(rename = "@Default", default)]
    pub default: DmxValue,

    #[serde(rename = "@PhysicalFrom", default)]
    pub physical_from: Float,

    #[serde(rename = "@PhysicalTo", default = "default_physical_to_one")]
    pub physical_to: Float,

    #[serde(rename = "@RealFade", default)]
    pub real_fade: Float,

    #[serde(rename = "@RealAcceleration", default)]
    pub real_acceleration: Float,

    /// Optional link to a wheel.
    #[serde(rename = "@Wheel", default)]
    pub wheel: Option<Node>,

    /// Optional link to an emitter.
    #[serde(rename = "@Emitter", default)]
    pub emitter: Option<Node>,

    /// Optional link to a filter.
    #[serde(rename = "@Filter", default)]
    pub filter: Option<Node>,

    /// Optional link to a color space.
    #[serde(rename = "@ColorSpace", default)]
    pub color_space: Option<Node>,

    /// Optional link to a gamut.
    #[serde(rename = "@Gamut", default)]
    pub gamut: Option<Node>,

    /// Optional link to a DMX channel or channel function (for mode dependencies).
    #[serde(rename = "@ModeMaster", default)]
    pub mode_master: Option<Node>,

    /// Start DMX value for mode dependency range.
    #[serde(rename = "@ModeFrom", default)]
    pub mode_from: DmxValue,

    /// End DMX value for mode dependency range.
    #[serde(rename = "@ModeTo", default)]
    pub mode_to: DmxValue,

    /// Optional link to a DMX profile.
    #[serde(rename = "@DMXProfile", default)]
    pub dmx_profile: Option<Node>,

    /// Minimum physical value for DMX profile. Default: PhysicalFrom.
    #[serde(rename = "@Min", default)]
    pub min: Option<Float>,

    /// Maximum physical value for DMX profile. Default: PhysicalTo.
    #[serde(rename = "@Max", default)]
    pub max: Option<Float>,

    /// Custom name for command-based protocols (OSC etc.).
    #[serde(rename = "@CustomName", default)]
    pub custom_name: String,

    #[serde(rename = "ChannelSet", default)]
    pub channel_sets: Vec<ChannelSet>,

    #[serde(rename = "SubChannelSet", default)]
    pub sub_channel_sets: Vec<SubChannelSet>,
}

fn default_physical_to_one() -> Float {
    Float(1.0)
}

/// A channel set — defines a named DMX sub-range within a channel function.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ChannelSet {
    /// Name of the channel set. Default: empty.
    #[serde(rename = "@Name", default)]
    pub name: Name,

    /// Start DMX value for this set.
    #[serde(rename = "@DMXFrom", default)]
    pub dmx_from: DmxValue,

    #[serde(rename = "@PhysicalFrom", default)]
    pub physical_from: Option<Float>,

    #[serde(rename = "@PhysicalTo", default)]
    pub physical_to: Option<Float>,

    /// Wheel slot index (1-based). 0 means no slot.
    #[serde(rename = "@WheelSlotIndex", default)]
    pub wheel_slot_index: Int,
}

/// A sub channel set — defines physical sub-divisions within a channel function.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct SubChannelSet {
    #[serde(rename = "@Name", default)]
    pub name: Name,

    #[serde(rename = "@PhysicalFrom", default)]
    pub physical_from: Float,

    #[serde(rename = "@PhysicalTo", default = "default_physical_to_one")]
    pub physical_to: Float,

    /// Link to the sub-physical unit.
    #[serde(rename = "@SubPhysicalUnit", default)]
    pub sub_physical_unit: Option<Node>,

    /// Optional link to a DMX profile.
    #[serde(rename = "@DMXProfile", default)]
    pub dmx_profile: Option<Node>,
}

/// Collection of relations between channels.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Relations {
    #[serde(rename = "Relation", default)]
    pub relations: Vec<Relation>,
}

/// A relation between a master DMX channel and a following channel function.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Relation {
    #[serde(rename = "@Name")]
    pub name: Name,

    /// Link to the master DMX channel; starting point: DMX mode.
    #[serde(rename = "@Master")]
    pub master: Node,

    /// Link to the following channel function; starting point: DMX mode.
    #[serde(rename = "@Follower")]
    pub follower: Node,

    #[serde(rename = "@Type")]
    pub relation_type: RelationType,
}

/// The type of relationship between a master and follower channel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum RelationType {
    /// The follower value is multiplied by the master value.
    Multiply,
    /// The master value overrides the follower value.
    Override,
}

/// Collection of fixture type macros.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct FtMacros {
    #[serde(rename = "FTMacro", default)]
    pub macros: Vec<FtMacro>,
}

/// A DMX macro — defines a DMX sequence the control system can execute.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct FtMacro {
    #[serde(rename = "@Name")]
    pub name: Name,

    /// Optional link to a channel function.
    #[serde(rename = "@ChannelFunction", default)]
    pub channel_function: Option<Node>,

    #[serde(rename = "MacroDMX", default)]
    pub macro_dmx: Option<MacroDmx>,
}

/// A DMX sequence within a macro.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct MacroDmx {
    #[serde(rename = "MacroDMXStep", default)]
    pub steps: Vec<MacroDmxStep>,
}

/// A single step in a DMX macro sequence.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MacroDmxStep {
    /// Duration of the step. Default: 1 second.
    #[serde(rename = "@Duration", default = "default_duration")]
    pub duration: Float,

    #[serde(rename = "MacroDMXValue", default)]
    pub values: Vec<MacroDmxValue>,
}

fn default_duration() -> Float {
    Float(1.0)
}

/// A DMX value within a macro step.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct MacroDmxValue {
    #[serde(rename = "@Value")]
    pub value: DmxValue,

    /// Link to a DMX channel; starting node: DMX channel collect.
    #[serde(rename = "@DMXChannel")]
    pub dmx_channel: Node,
}

#[cfg(test)]
mod tests {
    use super::*;
    use quick_xml::de::from_str;

    #[test]
    fn parse_dmx_break_number() {
        let b: DmxBreak = "1".parse().unwrap();
        assert_eq!(b, DmxBreak::Number(1));
        assert_eq!(b.to_string(), "1");
    }

    #[test]
    fn parse_dmx_break_overwrite() {
        let b: DmxBreak = "Overwrite".parse().unwrap();
        assert_eq!(b, DmxBreak::Overwrite);
        assert_eq!(b.to_string(), "Overwrite");
    }

    #[test]
    fn parse_offset_none() {
        let o: DmxChannelOffset = "None".parse().unwrap();
        assert_eq!(o, DmxChannelOffset::None);
        assert_eq!(o.to_string(), "None");
    }

    #[test]
    fn parse_offset_single() {
        let o: DmxChannelOffset = "3".parse().unwrap();
        assert_eq!(o, DmxChannelOffset::Addresses(vec![3]));
        assert_eq!(o.to_string(), "3");
    }

    #[test]
    fn parse_offset_multiple() {
        let o: DmxChannelOffset = "1,2,3".parse().unwrap();
        assert_eq!(o, DmxChannelOffset::Addresses(vec![1, 2, 3]));
        assert_eq!(o.to_string(), "1,2,3");
    }

    #[test]
    fn parse_minimal_dmx_mode() {
        let xml = r#"
<DMXModes>
  <DMXMode Name="Mode1" Description="Test" Geometry="Master">
    <DMXChannels>
      <DMXChannel DMXBreak="1" Offset="1" Geometry="Master" Highlight="255/1">
        <LogicalChannel Attribute="Dimmer" Snap="No" Master="Grand" MibFade="0.0" DMXChangeTimeLimit="0.0">
          <ChannelFunction Name="Dimmer1" Attribute="Dimmer" DMXFrom="0/1" Default="0/1" PhysicalFrom="0.0" PhysicalTo="1.0" RealFade="0.0" RealAcceleration="0.0" OriginalAttribute="">
            <ChannelSet Name="Min" DMXFrom="0/1" WheelSlotIndex="0"/>
            <ChannelSet Name="Max" DMXFrom="255/1" WheelSlotIndex="0"/>
          </ChannelFunction>
        </LogicalChannel>
      </DMXChannel>
    </DMXChannels>
    <Relations/>
    <FTMacros/>
  </DMXMode>
</DMXModes>
"#;
        let modes: DmxModes = from_str(xml).expect("parse failed");
        assert_eq!(modes.modes.len(), 1);
        let mode = &modes.modes[0];
        assert_eq!(mode.name.to_string(), "Mode1");
        assert_eq!(mode.description, "Test");
        assert_eq!(mode.geometry.to_string(), "Master");
        assert_eq!(mode.dmx_channels.channels.len(), 1);

        let ch = &mode.dmx_channels.channels[0];
        assert_eq!(ch.dmx_break, DmxBreak::Number(1));
        assert_eq!(ch.offset, DmxChannelOffset::Addresses(vec![1]));
        assert_eq!(
            ch.highlight,
            DmxValue::Value {
                value: 255,
                byte_count: 1,
                byte_shifting: false
            }
        );
        assert_eq!(ch.logical_channels.len(), 1);

        let lc = &ch.logical_channels[0];
        assert_eq!(lc.channel_functions.len(), 1);

        let cf = &lc.channel_functions[0];
        assert_eq!(cf.channel_sets.len(), 2);
        assert_eq!(cf.channel_sets[0].name.to_string(), "Min");
    }

    #[test]
    fn parse_dmx_break_overwrite_channel() {
        let xml = r#"
<DMXModes>
  <DMXMode Name="RefMode" Geometry="Master" Description="">
    <DMXChannels>
      <DMXChannel DMXBreak="Overwrite" Offset="1" Geometry="Pixel" Highlight="255/1">
        <LogicalChannel Attribute="ColorAdd_R" Snap="No" Master="None" MibFade="0.0" DMXChangeTimeLimit="0.0">
          <ChannelFunction Name="Red1" DMXFrom="0/1" Default="255/1" PhysicalFrom="0.0" PhysicalTo="1.0" RealFade="0.0" RealAcceleration="0.0" OriginalAttribute=""/>
        </LogicalChannel>
      </DMXChannel>
    </DMXChannels>
    <Relations/>
    <FTMacros/>
  </DMXMode>
</DMXModes>
"#;
        let modes: DmxModes = from_str(xml).expect("parse failed");
        let ch = &modes.modes[0].dmx_channels.channels[0];
        assert_eq!(ch.dmx_break, DmxBreak::Overwrite);
    }

    #[test]
    fn parse_relations() {
        let xml = r#"
<DMXModes>
  <DMXMode Name="Mode1" Geometry="Body" Description="">
    <DMXChannels/>
    <Relations>
      <Relation Name="VirtualDimmer" Master="Pixel_Dimmer" Follower="Pixel_ColorAdd_R.ColorAdd_R.ColorAdd_R 1" Type="Multiply"/>
    </Relations>
    <FTMacros/>
  </DMXMode>
</DMXModes>
"#;
        let modes: DmxModes = from_str(xml).expect("parse failed");
        let relations = &modes.modes[0].relations;
        assert_eq!(relations.relations.len(), 1);
        let r = &relations.relations[0];
        assert_eq!(r.relation_type, RelationType::Multiply);
    }

    #[test]
    fn parse_macro() {
        let xml = r#"
<DMXModes>
  <DMXMode Name="Mode1" Geometry="Body" Description="">
    <DMXChannels/>
    <Relations/>
    <FTMacros>
      <FTMacro Name="ResetAll">
        <MacroDMX>
          <MacroDMXStep Duration="1.0">
            <MacroDMXValue Value="128/1" DMXChannel="Body_Dimmer"/>
          </MacroDMXStep>
        </MacroDMX>
      </FTMacro>
    </FTMacros>
  </DMXMode>
</DMXModes>
"#;
        let modes: DmxModes = from_str(xml).expect("parse failed");
        let macros = &modes.modes[0].ft_macros;
        assert_eq!(macros.macros.len(), 1);
        let m = &macros.macros[0];
        assert_eq!(m.name.to_string(), "ResetAll");
        let dmx = m.macro_dmx.as_ref().unwrap();
        assert_eq!(dmx.steps.len(), 1);
        assert_eq!(dmx.steps[0].values.len(), 1);
    }

    #[test]
    fn parse_sub_channel_set() {
        let xml = r#"
<ChannelFunction Name="Pan" DMXFrom="0/1" Default="128/1" PhysicalFrom="-180.0" PhysicalTo="180.0" RealFade="0.0" RealAcceleration="0.0" OriginalAttribute="">
  <SubChannelSet Name="PanSpeed" PhysicalFrom="0.0" PhysicalTo="100.0" SubPhysicalUnit="Pan.Speed"/>
</ChannelFunction>
"#;
        let cf: ChannelFunction = from_str(xml).expect("parse failed");
        assert_eq!(cf.sub_channel_sets.len(), 1);
        assert_eq!(cf.sub_channel_sets[0].name.to_string(), "PanSpeed");
    }
}
