//! Read only the bounded YAML preamble. Plain Markdown starts at byte zero.
use serde::Deserialize;
use std::io::{BufRead, BufReader, Read};

#[derive(Default, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
pub(crate) struct Header {
    pub name: Option<String>,
    pub description: Option<String>,
    pub disable_model_invocation: bool,
}

pub(crate) fn read(file: &std::fs::File) -> Option<(Header, u64)> {
    let mut reader = BufReader::new(file.take(16 * 1024));
    let mut line = String::new();
    let mut offset = reader.read_line(&mut line).ok()?;
    if line.trim_end().trim_start_matches('\u{feff}') != "---" {
        return Some((Header::default(), 0));
    }
    let mut yaml = String::new();
    loop {
        line.clear();
        let size = reader.read_line(&mut line).ok()?;
        if size == 0 {
            return None;
        }
        offset += size;
        if matches!(line.trim_end(), "---" | "...") {
            let header = if yaml.trim().is_empty() {
                Header::default()
            } else {
                serde_saphyr::from_str(&yaml).ok()?
            };
            return Some((header, offset as u64));
        }
        yaml.push_str(&line);
    }
}
