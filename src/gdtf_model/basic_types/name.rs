use std::fmt;

use serde::de::{Error as DeError, Visitor};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// A validated GDTF name string.
///
/// GDTF names may only contain the characters defined in the spec:
/// alphanumerics plus a restricted set of punctuation
/// (`" # % ' ( ) * + - / : ; < = > @ _ \``).  Control characters,
/// dots, brackets, and most symbols are excluded.
///
/// Use [`Name::new`] to create a validated `Name`, or [`sanitize_name`]
/// to strip invalid characters from an arbitrary string.
///
/// `Name` serializes / deserializes as a plain XML string attribute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Name(String);

impl Name {
    /// Creates a new validated `Name`. Returns an error if any character is not allowed by the GDTF spec.
    pub fn new(input: &str) -> Result<Self, String> {
        for c in input.chars() {
            if !is_gdtf_char_allowed(c) {
                return Err(format!("Char '{}' is not allowed in GDTF!", c));
            }
        }
        Ok(Name(input.to_string()))
    }

    /// Returns the inner string as a `&str`.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for Name {
    fn default() -> Self {
        Name("".to_string())
    }
}

impl Serialize for Name {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.0)
    }
}

impl<'de> Deserialize<'de> for Name {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct NameVisitor;
        impl<'v> Visitor<'v> for NameVisitor {
            type Value = Name;
            fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
                f.write_str("a valid GDTF name")
            }
            fn visit_str<E: DeError>(self, v: &str) -> Result<Self::Value, E> {
                Name::new(v).map_err(E::custom)
            }
        }
        deserializer.deserialize_str(NameVisitor)
    }
}

impl fmt::Display for Name {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Strip all characters that are not allowed in a GDTF name.
///
/// This is useful when constructing names programmatically from user-supplied
/// strings that may contain illegal characters.
pub fn sanitize_name(input: &str) -> String {
    input.chars().filter(|&c| is_gdtf_char_allowed(c)).collect()
}

fn is_gdtf_char_allowed(c: char) -> bool {
    match c {
        '0'..='9'
        | 'a'..='z'
        | 'A'..='Z'
        | ' '
        | '"'
        | '#'
        | '%'
        | '\''
        | '('
        | ')'
        | '*'
        | '+'
        | '-'
        | '/'
        | ':'
        | ';'
        | '<'
        | '='
        | '>'
        | '@'
        | '_'
        | '`' => true,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_name_string() {
        let name = Name::new("YAY");
        assert!(name.is_ok(), "Should read the string correctly");
        assert_eq!(name.unwrap().as_str(), "YAY");
    }

    #[test]
    fn create_name_display() {
        let name = Name::new("YAY");
        assert!(name.is_ok(), "Should read the string correctly");
        assert_eq!(name.unwrap().to_string(), "YAY");
    }

    #[test]
    fn parse_name_ok() {
        let name = sanitize_name("ABC!$&,.?[]\\^{}|~\n\r\t");
        assert_eq!(name.as_str(), "ABC");
    }
}
