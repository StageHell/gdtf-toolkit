use serde::{Deserialize, Serialize};

use crate::gdtf_model::basic_types::{Uint};

/// Collection of device type revisions.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct Revisions {
    #[serde(rename = "Revision", default)]
    pub revisions: Vec<Revision>,
}

/// A single revision in the device type history.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Revision {
    /// User-defined text for this revision.
    #[serde(rename = "@Text", default)]
    pub text: String,

    /// Revision date and time in ISO format: "yyyy-mm-ddThh:mm:ss".
    #[serde(rename = "@Date", default)]
    pub date: String,

    /// ID of the user who uploaded the GDTF file.
    #[serde(rename = "@UserID", default)]
    pub user_id: Uint,

    /// Name of the software that last modified this revision.
    #[serde(rename = "@ModifiedBy", default)]
    pub modified_by: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use quick_xml::de::from_str;

    #[test]
    fn parse_revisions() {
        let xml = r#"
<Revisions>
  <Revision Text="Initial release" Date="2021-01-15T10:00:00" UserID="42" ModifiedBy="GDTF Builder"/>
  <Revision Date="2022-06-01T08:30:00"/>
</Revisions>
"#;
        let revs: Revisions = from_str(xml).expect("parse failed");
        assert_eq!(revs.revisions.len(), 2);

        let r = &revs.revisions[0];
        assert_eq!(r.text, "Initial release");
        assert_eq!(r.date, "2021-01-15T10:00:00");
        assert_eq!(r.user_id, Uint(42));
        assert_eq!(r.modified_by, "GDTF Builder");

        let r2 = &revs.revisions[1];
        assert_eq!(r2.text, "");
        assert_eq!(r2.date, "2022-06-01T08:30:00");
        assert_eq!(r2.user_id, Uint(0));
    }

    #[test]
    fn parse_empty_revisions() {
        let xml = "<Revisions/>";
        let revs: Revisions = from_str(xml).expect("parse failed");
        assert!(revs.revisions.is_empty());
    }
}
