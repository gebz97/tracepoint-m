use quick_xml::escape::unescape;
use quick_xml::events::Event;
use quick_xml::Reader;
use std::io::BufRead;

#[derive(Debug, Clone)]
pub struct PackageRecord {
    pub name: String,
    pub version: String,
    pub release: Option<String>,
    pub epoch: Option<String>,
    pub arch: Option<String>,
    pub size_bytes: i64,
    pub summary: Option<String>,
    pub description: Option<String>,
}

#[derive(Debug, thiserror::Error)]
pub enum MetadataError {
    #[error("XML parse error: {0}")]
    Xml(#[from] quick_xml::Error),
    #[error("UTF-8 error: {0}")]
    Utf8(#[from] std::str::Utf8Error),
    #[error("escape error: {0}")]
    Escape(#[from] quick_xml::escape::EscapeError),
    #[error("unsupported metadata format: {0}")]
    UnsupportedFormat(String),
    #[error("missing required field: {0}")]
    MissingField(String),
}

/// Parse RPM primary.xml from a BufRead source.
pub fn parse_primary_xml(reader: impl BufRead) -> Result<Vec<PackageRecord>, MetadataError> {
    let mut reader = Reader::from_reader(reader);
    let mut buf = Vec::new();
    let mut packages = Vec::new();
    let mut current: Option<PackageRecord> = None;
    let mut in_package = false;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_string();
                match tag.as_str() {
                    "package" => {
                        in_package = true;
                        current = Some(PackageRecord {
                            name: String::new(),
                            version: String::new(),
                            release: None,
                            epoch: None,
                            arch: None,
                            size_bytes: 0,
                            summary: None,
                            description: None,
                        });
                    }
                    "size" if in_package => {
                        if let Some(pkg) = &mut current {
                            for attr in e.attributes().flatten() {
                                if attr.key.as_ref() == b"package" {
                                    pkg.size_bytes = match String::from_utf8_lossy(&attr.value).parse() {
                                        Ok(v) => v,
                                        Err(_) => 0,
                                    };
                                }
                            }
                        }
                    }
                    "name" if in_package => {
                        if let Some(text) = read_text(&mut reader, &mut buf)? {
                            if let Some(pkg) = &mut current {
                                pkg.name = text;
                            }
                        }
                    }
                    "version" if in_package => {
                        if let Some(pkg) = &mut current {
                            for attr in e.attributes().flatten() {
                                match attr.key.as_ref() {
                                    b"ver" => pkg.version = String::from_utf8_lossy(&attr.value).to_string(),
                                    b"rel" => pkg.release = Some(String::from_utf8_lossy(&attr.value).to_string()),
                                    b"epoch" => pkg.epoch = Some(String::from_utf8_lossy(&attr.value).to_string()),
                                    _ => {}
                                }
                            }
                        }
                    }
                    "arch" if in_package => {
                        if let Some(text) = read_text(&mut reader, &mut buf)? {
                            if let Some(pkg) = &mut current {
                                pkg.arch = Some(text);
                            }
                        }
                    }
                    "summary" if in_package => {
                        if let Some(text) = read_text(&mut reader, &mut buf)? {
                            if let Some(pkg) = &mut current {
                                pkg.summary = Some(text);
                            }
                        }
                    }
                    "description" if in_package => {
                        if let Some(text) = read_text(&mut reader, &mut buf)? {
                            if let Some(pkg) = &mut current {
                                pkg.description = Some(text);
                            }
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::End(ref e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if tag == "package" && in_package {
                    if let Some(pkg) = current.take() {
                        if !pkg.name.is_empty() && !pkg.version.is_empty() {
                            packages.push(pkg);
                        }
                    }
                    in_package = false;
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(e.into()),
            _ => {}
        }
        buf.clear();
    }

    Ok(packages)
}

/// Parse the primary.xml location from repomd.xml.
pub fn parse_repomd_primary_location(repomd_xml: &str) -> Option<String> {
    let mut reader = Reader::from_str(repomd_xml);
    let mut buf = Vec::new();
    let mut in_data = false;
    let mut current_href = None;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) | Ok(Event::Empty(ref e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_string();
                match tag.as_str() {
                    "data" => {
                        for attr in e.attributes().flatten() {
                            if attr.key.as_ref() == b"type" && attr.value.as_ref() == b"primary" {
                                in_data = true;
                            }
                        }
                    }
                    "location" if in_data => {
                        for attr in e.attributes().flatten() {
                            if attr.key.as_ref() == b"href" {
                                current_href = Some(String::from_utf8_lossy(&attr.value).to_string());
                            }
                        }
                    }
                    _ => {}
                }
            }
            Ok(Event::End(ref e)) => {
                let tag = String::from_utf8_lossy(e.name().as_ref()).to_string();
                if tag == "data" && in_data {
                    break;
                }
            }
            Ok(Event::Eof) => break,
            Err(_) => break,
            _ => {}
        }
        buf.clear();
    }

    current_href
}

fn read_text(reader: &mut Reader<impl BufRead>, buf: &mut Vec<u8>) -> Result<Option<String>, MetadataError> {
    match reader.read_event_into(buf) {
        Ok(Event::Text(ref e)) => {
            let raw = std::str::from_utf8(e.as_ref())?;
            Ok(Some(unescape(raw)?.to_string()))
        }
        Ok(_) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_primary_xml() -> Result<(), Box<dyn std::error::Error>> {
        let xml = r#"
        <metadata>
            <package>
                <name>bash</name>
                <arch>x86_64</arch>
                <version epoch="0" ver="5.1.8" rel="6.el9"/>
                <size package="1048576"/>
                <summary>GNU Bourne Again shell</summary>
                <description>The GNU Bourne Again shell.</description>
            </package>
            <package>
                <name>coreutils</name>
                <arch>x86_64</arch>
                <version epoch="0" ver="8.32" rel="34.el9"/>
                <size package="2097152"/>
                <summary>Core utilities</summary>
                <description>Core utilities for the system.</description>
            </package>
        </metadata>
        "#;

        let packages = parse_primary_xml(xml.as_bytes())
            .map_err(|e| -> Box<dyn std::error::Error> { Box::new(e) })?;
        assert_eq!(packages.len(), 2);

        assert_eq!(packages[0].name, "bash");
        assert_eq!(packages[0].version, "5.1.8");
        assert_eq!(packages[0].release.as_deref(), Some("6.el9"));
        assert_eq!(packages[0].epoch.as_deref(), Some("0"));
        assert_eq!(packages[0].arch.as_deref(), Some("x86_64"));
        assert_eq!(packages[0].size_bytes, 1048576);
        assert_eq!(packages[0].summary.as_deref(), Some("GNU Bourne Again shell"));

        assert_eq!(packages[1].name, "coreutils");
        assert_eq!(packages[1].version, "8.32");
        assert_eq!(packages[1].release.as_deref(), Some("34.el9"));
        Ok(())
    }

    #[test]
    fn test_parse_repomd_primary_location() {
        let xml = r#"
        <repomd>
            <data type="other">
                <location href="repodata/other.xml.gz"/>
            </data>
            <data type="primary">
                <location href="repodata/primary.xml.gz"/>
            </data>
            <data type="filelists">
                <location href="repodata/filelists.xml.gz"/>
            </data>
        </repomd>
        "#;

        let location = parse_repomd_primary_location(xml);
        assert_eq!(location.as_deref(), Some("repodata/primary.xml.gz"));
    }
}
