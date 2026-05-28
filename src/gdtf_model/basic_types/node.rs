use serde::{Deserialize, Serialize};
use std::str::FromStr;

/// A dot-separated path to a named node in the GDTF object tree.
///
/// GDTF uses `Node` references to link one element to another by name,
/// e.g. `"Emitter.Red"` refers to a child named `"Red"` inside `"Emitter"`.
///
/// A `Node` is parsed from a string such as `"Group.Child.Leaf"` and stores
/// the individual path segments.  Empty paths and paths with consecutive dots
/// (e.g. `"a..b"`) are rejected.
///
/// # Examples
///
/// ```
/// use gdtf_toolkit::gdtf_model::basic_types::Node;
///
/// let node: Node = "Emitter.Red".parse().unwrap();
/// assert_eq!(node.get(0), Some("Emitter"));
/// assert_eq!(node.get(1), Some("Red"));
/// assert_eq!(node.as_str(), "Emitter.Red");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Node {
    /// Ordered path segments split on `'.'`.
    pub segments: Vec<String>,
}

impl Node {
    /// Creates a new `Node` from the given path segments.
    pub fn new(segments: Vec<String>) -> Self {
        Self { segments }
    }

    /// Returns the dot-joined path string.
    pub fn as_str(&self) -> String {
        self.segments.join(".")
    }

    /// Returns the number of path segments.
    pub fn len(&self) -> usize {
        self.segments.len()
    }

    /// Returns `true` if the path has no segments.
    pub fn is_empty(&self) -> bool {
        self.segments.is_empty()
    }

    /// Returns the segment at the given index, or `None` if out of bounds.
    pub fn get(&self, index: usize) -> Option<&str> {
        self.segments.get(index).map(|s| s.as_str())
    }
}

impl FromStr for Node {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.trim().is_empty() {
            return Err("NodePath cannot be empty".to_string());
        }

        let segments: Vec<String> = s.split('.').map(|seg| seg.trim().to_string()).collect();

        if segments.iter().any(|seg| seg.is_empty()) {
            return Err("NodePath segments cannot be empty (e.g., 'node..node')".to_string());
        }

        Ok(Node { segments })
    }
}

impl Serialize for Node {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.segments.join("."))
    }
}

impl<'de> Deserialize<'de> for Node {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_path() {
        let path = Node::from_str("crazy.path.yay");
        assert!(path.is_ok());
        assert_eq!(
            path.unwrap(),
            Node {
                segments: vec!["crazy".to_string(), "path".to_string(), "yay".to_string()]
            }
        );
    }
    #[test]
    fn reject_path() {
        let path = Node::from_str("crazy.path..ohNo");
        assert!(path.is_err());
    }
    #[test]
    fn reject_empty_path() {
        let path = Node::from_str("");
        assert!(path.is_err());
    }
}
