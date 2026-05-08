use serde::{Deserialize, Serialize};

use crate::gdtf_model::basic_types::{ColorCie, Coordinate, Float, Name, Node, Resource, Rotation};

/// Container for `<Wheels>` — the list of color, gobo, and animation wheels.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Wheels {
    #[serde(rename = "Wheel")]
    pub wheels: Vec<Wheel>,
}

/// A single physical or virtual wheel of the fixture type.
///
/// As children, a wheel can have a mix of `<Slot>`, `<Facet>`, and `<AnimationSystem>` nodes.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Wheel {
    #[serde(rename = "@Name")]
    pub name: Name,

    #[serde(rename = "Slot", default)]
    pub slots: Vec<Slot>,

    #[serde(rename = "Facet", default)]
    pub facets: Vec<Facet>,

    #[serde(rename = "AnimationSystem", default)]
    pub animation_system: Option<AnimationSystem>,
}

/// Animation system disk description for animation wheels.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AnimationSystem {
    /// First spline point (x,y) relative to the center of the media file.
    #[serde(rename = "@P1")]
    pub p1: Coordinate,

    /// Second spline point (x,y).
    #[serde(rename = "@P2")]
    pub p2: Coordinate,

    /// Third spline point (x,y).
    #[serde(rename = "@P3")]
    pub p3: Coordinate,

    /// Radius of the visible section circle.
    #[serde(rename = "@Radius")]
    pub radius: Float,
}

/// A prism facet child of a wheel slot.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Facet {
    #[serde(rename = "@Color")]
    pub color: ColorCie,

    #[serde(rename = "@Rotation")]
    pub rotation: Rotation,
}

/// A single slot on a wheel.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Slot {
    #[serde(rename = "@Name")]
    pub name: Name,

    #[serde(rename = "@Color")]
    pub color: ColorCie,

    #[serde(rename = "@Filter")]
    pub filter: Option<Node>,

    #[serde(rename = "@MediaFileName")]
    pub media_file_name: Option<Resource>,

    /// Prism facets for this slot (only for prism wheel slots).
    #[serde(rename = "Facet", default)]
    pub facets: Vec<Facet>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use quick_xml::de::from_str;

    #[test]
    fn parse_wheels_with_slots() {
        let xml = r#"
<Wheels>
  <Wheel Name="ColorWheel">
    <Slot Name="Open" Color="0.312700,0.329000,100.000000"/>
    <Slot Name="Red" Color="0.685700,0.291500,21.260000"/>
  </Wheel>
</Wheels>
"#;
        let wheels: Wheels = from_str(xml).expect("parse failed");
        assert_eq!(wheels.wheels.len(), 1);
        let w = &wheels.wheels[0];
        assert_eq!(w.name.to_string(), "ColorWheel");
        assert_eq!(w.slots.len(), 2);
        assert!(w.animation_system.is_none());
    }

    #[test]
    fn parse_wheel_with_animation_system() {
        let xml = r#"
<Wheels>
  <Wheel Name="AnimWheel">
    <AnimationSystem
        P1="0.000000,0.000000"
        P2="1.000000,0.000000"
        P3="0.500000,1.000000"
        Radius="0.500000"
    />
  </Wheel>
</Wheels>
"#;
        let wheels: Wheels = from_str(xml).expect("parse failed");
        let w = &wheels.wheels[0];
        assert!(w.animation_system.is_some());
        let anim = w.animation_system.as_ref().unwrap();
        assert_eq!(anim.radius, Float(0.5));
    }

    #[test]
    fn parse_wheel_with_facets() {
        let xml = r#"
<Wheels>
  <Wheel Name="PrismWheel">
    <Slot Name="3-Facet" Color="0.312700,0.329000,100.000000">
      <Facet
          Color="0.312700,0.329000,100.000000"
          Rotation="{1.000000,0.000000,0.000000},{0.000000,1.000000,0.000000},{0.000000,0.000000,1.000000}"
      />
    </Slot>
  </Wheel>
</Wheels>
"#;
        let wheels: Wheels = from_str(xml).expect("parse failed");
        let slot = &wheels.wheels[0].slots[0];
        assert_eq!(slot.facets.len(), 1);
    }

    #[test]
    fn parse_wheel_with_top_level_facets() {
        // Wheel-level Facets (as opposed to Slot-level) — used in older styles
        let xml = r#"
<Wheels>
  <Wheel Name="MonoChromeColorWheel">
    <Facet
        Color="0.312700,0.329000,100.000000"
        Rotation="{1.000000,0.000000,0.000000},{0.000000,1.000000,0.000000},{0.000000,0.000000,1.000000}"
    />
  </Wheel>
</Wheels>
"#;
        let wheels: Wheels = from_str(xml).expect("parse failed");
        assert_eq!(wheels.wheels[0].facets.len(), 1);
    }
}
