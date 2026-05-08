use crate::gdtf_model::gdtf::Gdtf;

/// Parse a GDTF `description.xml` from raw UTF-8 bytes.
///
/// This is the low-level entry point used internally by [`parse_gdtf_file`](crate::parse_gdtf_file).
/// It is also useful when you have already extracted the XML content from a `.gdtf`
/// archive yourself, or when testing with in-memory fixtures.
///
/// # Errors
///
/// Returns an error if the bytes are not valid UTF-8 or if the XML does not
/// conform to the GDTF v1.2 schema.
///
/// # Example
///
/// ```no_run
/// use gdtf_parser::parse_gdtf_from_xml;
///
/// let xml = std::fs::read("description.xml").unwrap();
/// let gdtf = parse_gdtf_from_xml(&xml).unwrap();
/// println!("{}", gdtf.fixture_type.name);
/// ```
pub fn parse_gdtf_from_xml(xml: &[u8]) -> Result<Gdtf, Box<dyn std::error::Error>> {
    let s = std::str::from_utf8(xml)?;
    let gdtf: Gdtf = quick_xml::de::from_str(s)?;
    Ok(gdtf)
}

#[cfg(test)]
mod xml_tests {
    use std::fs;

    use super::*;
    use insta::assert_yaml_snapshot;

    #[test]
    fn parse_gdtf_xml_snapshot() {
        let xml = fs::read("tests/data/description.xml").unwrap();
        let ft = parse_gdtf_from_xml(&xml).expect("Parsing should succeed");
        assert_yaml_snapshot!(ft);
    }
    #[test]
    fn parse_full_gdtf_xml_snapshot() {
        let xml = fs::read("tests/data/full_description.xml").unwrap();
        let ft = parse_gdtf_from_xml(&xml).expect("Parsing should succeed");
        assert_yaml_snapshot!(ft);
    }
    #[test]
    fn parse_real_gdtf_xml_snapshot() {
        let xml = fs::read("tests/data/real_description.xml").unwrap();
        let ft = parse_gdtf_from_xml(&xml).expect("Parsing should succeed");
        assert_yaml_snapshot!(ft);
    }
}
