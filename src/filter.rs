//! Filtering and table formatting for mount entries.

use crate::mounts::MountEntry;

/// Filesystem types hidden unless --all is passed.
const PSEUDO_TYPES: [&str; 6] = ["proc", "sysfs", "devtmpfs", "tmpfs", "cgroup2", "devpts"];

/// Selection criteria gathered from the command line.
#[derive(Debug, Default, Clone)]
pub struct Filter {
    pub fstype: Option<String>,
    pub option: Option<String>,
    pub source_prefix: Option<String>,
    pub include_pseudo: bool,
}

impl Filter {
    /// Keep only entries matching every configured criterion.
    pub fn apply(&self, entries: &[MountEntry]) -> Vec<MountEntry> {
        entries.iter().filter(|entry| self.matches(entry)).cloned().collect()
    }

    fn matches(&self, entry: &MountEntry) -> bool {
        if let Some(ref want) = self.fstype {
            if &entry.fstype != want {
                return false;
            }
        }
        if let Some(ref opt) = self.option {
            if !entry.has_option(opt) {
                return false;
            }
        }
        if let Some(ref prefix) = self.source_prefix {
            if !entry.source.starts_with(prefix.as_str()) {
                return false;
            }
        }
        if !self.include_pseudo && PSEUDO_TYPES.contains(&entry.fstype.as_str()) {
            return false;
        }
        true
    }
}

/// Column widths used when rendering the table.
struct Widths {
    source: usize,
    target: usize,
    fstype: usize,
}

fn measure(entries: &[MountEntry]) -> Widths {
    let mut widths = Widths { source: 6, target: 6, fstype: 7 };
    for entry in entries {
        widths.source = widths.source.max(entry.source.chars().count());
        widths.target = widths.target.max(entry.target.chars().count());
        widths.fstype = widths.fstype.max(entry.fstype.chars().count());
    }
    widths
}

/// Render a header plus one row per entry.
pub fn render(entries: &[MountEntry], with_options: bool) -> String {
    let widths = measure(entries);
    let mut out = String::new();
    out.push_str(&format!(
        "{:<sw$}  {:<tw$}  {:<fw$}",
        "SOURCE",
        "TARGET",
        "TYPE",
        sw = widths.source,
        tw = widths.target,
        fw = widths.fstype
    ));
    if with_options {
        out.push_str("  OPTIONS");
    }
    out.push('\n');
    for entry in entries {
        out.push_str(&format!(
            "{:<sw$}  {:<tw$}  {:<fw$}",
            entry.source,
            entry.target,
            entry.fstype,
            sw = widths.source,
            tw = widths.target,
            fw = widths.fstype
        ));
        if with_options {
            out.push_str("  ");
            out.push_str(&entry.option_string());
        }
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mounts::parse_table;

    fn sample() -> Vec<MountEntry> {
        parse_table(
            "/dev/sda1 / ext4 rw,relatime 0 0\nproc /proc proc rw,nosuid 0 0\n/dev/sdb1 /data xfs rw,noatime 0 0\n",
        )
    }

    #[test]
    fn filters_by_type() {
        let filter = Filter { fstype: Some("ext4".into()), ..Filter::default() };
        let rows = filter.apply(&sample());
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].target, "/");
    }

    #[test]
    fn filters_by_option() {
        let filter = Filter { option: Some("noatime".into()), ..Filter::default() };
        let rows = filter.apply(&sample());
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].fstype, "xfs");
    }

    #[test]
    fn hides_pseudo_filesystems_by_default() {
        assert_eq!(Filter::default().apply(&sample()).len(), 2);
    }

    #[test]
    fn pseudo_filesystems_can_be_included() {
        let filter = Filter { include_pseudo: true, ..Filter::default() };
        assert_eq!(filter.apply(&sample()).len(), 3);
    }

    #[test]
    fn renders_header_and_rows() {
        let rows = Filter { fstype: Some("xfs".into()), ..Filter::default() }.apply(&sample());
        let text = render(&rows, false);
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(lines.len(), 2);
        assert!(lines[0].starts_with("SOURCE"));
        assert!(lines[1].contains("/data"));
    }
}
