//! Reading and parsing mount table entries from /proc/mounts.

use std::fs;
use std::io;
use std::path::Path;

/// One line of a mount table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MountEntry {
    pub source: String,
    pub target: String,
    pub fstype: String,
    pub options: Vec<String>,
}

impl MountEntry {
    /// True when the entry carries the given mount option.
    pub fn has_option(&self, name: &str) -> bool {
        self.options.iter().any(|opt| opt == name)
    }

    /// Options joined back into a comma separated string.
    pub fn option_string(&self) -> String {
        self.options.join(",")
    }
}

/// Decode the octal escapes the kernel writes for spaces and tabs.
fn unescape(field: &str) -> String {
    let bytes = field.as_bytes();
    let mut out = String::with_capacity(field.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 3 < bytes.len() {
            let digits = &field[i + 1..i + 4];
            if let Ok(code) = u8::from_str_radix(digits, 8) {
                out.push(code as char);
                i += 4;
                continue;
            }
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}

/// Parse a single mount table line. Returns None for blank or short lines.
pub fn parse_line(line: &str) -> Option<MountEntry> {
    let trimmed = line.trim();
    if trimmed.is_empty() || trimmed.starts_with('#') {
        return None;
    }
    let fields: Vec<&str> = trimmed.split_whitespace().collect();
    if fields.len() < 4 {
        return None;
    }
    let options = fields[3]
        .split(',')
        .filter(|opt| !opt.is_empty())
        .map(|opt| opt.to_string())
        .collect();
    Some(MountEntry {
        source: unescape(fields[0]),
        target: unescape(fields[1]),
        fstype: fields[2].to_string(),
        options,
    })
}

/// Parse a whole table, skipping lines that do not look like entries.
pub fn parse_table(text: &str) -> Vec<MountEntry> {
    text.lines().filter_map(parse_line).collect()
}

/// Read and parse the table at the given path.
pub fn load(path: &Path) -> io::Result<Vec<MountEntry>> {
    let text = fs::read_to_string(path)?;
    Ok(parse_table(&text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_typical_line() {
        let entry = parse_line("/dev/sda1 / ext4 rw,relatime 0 0").unwrap();
        assert_eq!(entry.source, "/dev/sda1");
        assert_eq!(entry.target, "/");
        assert_eq!(entry.fstype, "ext4");
        assert!(entry.has_option("rw"));
        assert!(!entry.has_option("ro"));
    }

    #[test]
    fn decodes_octal_escapes() {
        let entry = parse_line("/dev/sdb1 /mnt/my\\040disk vfat rw 0 0").unwrap();
        assert_eq!(entry.target, "/mnt/my disk");
    }

    #[test]
    fn skips_blank_and_comment_lines() {
        assert!(parse_line("   ").is_none());
        assert!(parse_line("# comment").is_none());
        assert!(parse_line("only two fields").is_none());
    }

    #[test]
    fn parses_multiple_lines() {
        let text = "/dev/a / ext4 rw 0 0\nproc /proc proc rw 0 0\n";
        let table = parse_table(text);
        assert_eq!(table.len(), 2);
        assert_eq!(table[1].fstype, "proc");
    }
}
