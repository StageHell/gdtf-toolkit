use serde::{Deserialize, Serialize};

/// Whether a model can have child geometries, per GDTF.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CanHaveChildren {
    Yes,
    No,
}

impl Default for CanHaveChildren {
    fn default() -> Self {
        CanHaveChildren::Yes
    }
}

impl CanHaveChildren {
    /// Returns the string representation of this value (`"Yes"` or `"No"`).
    pub fn as_str(self) -> &'static str {
        match self {
            CanHaveChildren::Yes => "Yes",
            CanHaveChildren::No => "No",
        }
    }
}

impl std::str::FromStr for CanHaveChildren {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim() {
            "Yes" => Ok(CanHaveChildren::Yes),
            "No" => Ok(CanHaveChildren::No),
            other => Err(format!(
                "invalid CanHaveChildren value: '{other}' (expected 'Yes' or 'No')"
            )),
        }
    }
}
#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::*;

    #[test]
    fn parse_from_string() {
        let result = CanHaveChildren::from_str("Yes");
        assert!(result.is_ok());
        let result = result.unwrap();
        assert_eq!(result, CanHaveChildren::Yes);
    }
}
