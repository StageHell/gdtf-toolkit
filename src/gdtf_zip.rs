use std::io::{BufReader, Read};
use std::{fs::File, path::Path};
use zip::ZipArchive;

/// Open a `.gdtf` ZIP archive and read the `description.xml` entry as a UTF-8 string.
pub fn read_gdtf_description(path: &Path) -> Result<String, Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    let mut archive = ZipArchive::new(reader)?;

    let mut xml_file = archive.by_name("description.xml")?;

    let mut content = String::new();
    xml_file.read_to_string(&mut content)?;

    Ok(content)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::ZipWriter;
    use zip::write::FileOptions;

    #[test]
    fn read_zip() {
        let path = Path::new("tests/example.gdtf");
        let file = File::create(&path).unwrap();

        let mut zip = ZipWriter::new(file);

        zip.start_file::<_, ()>("description.xml", FileOptions::default())
            .unwrap();

        let xml_content = "<?xml version='1.0' encoding='UTF-8'?><GDTF></GDTF>";
        zip.write_all(xml_content.as_bytes()).unwrap();
        zip.finish().unwrap();

        println!("Zip file created successfully!");

        let result = read_gdtf_description(path);
        assert!(result.is_ok(), "Should read the file correctly");
        assert_eq!(result.unwrap(), xml_content);

        let _ = std::fs::remove_file(path);
    }
}
