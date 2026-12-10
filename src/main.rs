//! mounts: print mounted filesystems filtered by type and options.

mod filter;
mod mounts;

use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "\
usage: mounts [options]

  --type FS        keep only this filesystem type
  --option OPT     keep only entries mounted with this option
  --source PREFIX  keep only sources starting with PREFIX
  --all            include pseudo filesystems (proc, sysfs, tmpfs, ...)
  --options        append the raw option string to each row
  --file PATH      read a saved table instead of /proc/mounts
  --help           print this message
";

#[derive(Debug)]
struct Args {
    filter: filter::Filter,
    show_options: bool,
    file: PathBuf,
}

fn value_for(argv: &[String], index: &mut usize, name: &str) -> Result<String, String> {
    *index += 1;
    argv.get(*index)
        .cloned()
        .ok_or_else(|| format!("{name} needs a value"))
}

fn parse_args(argv: &[String]) -> Result<Args, String> {
    let mut args = Args {
        filter: filter::Filter::default(),
        show_options: false,
        file: PathBuf::from("/proc/mounts"),
    };
    let mut index = 0;
    while index < argv.len() {
        match argv[index].as_str() {
            "--type" => args.filter.fstype = Some(value_for(argv, &mut index, "--type")?),
            "--option" => args.filter.option = Some(value_for(argv, &mut index, "--option")?),
            "--source" => {
                args.filter.source_prefix = Some(value_for(argv, &mut index, "--source")?)
            }
            "--file" => args.file = PathBuf::from(value_for(argv, &mut index, "--file")?),
            "--all" => args.filter.include_pseudo = true,
            "--options" => args.show_options = true,
            other => return Err(format!("unknown flag: {other}")),
        }
        index += 1;
    }
    Ok(args)
}

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    if argv.iter().any(|arg| arg == "--help" || arg == "-h") {
        print!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let args = match parse_args(&argv) {
        Ok(args) => args,
        Err(message) => {
            eprintln!("{message}");
            return ExitCode::from(2);
        }
    };
    let entries = match mounts::load(&args.file) {
        Ok(entries) => entries,
        Err(err) => {
            eprintln!("cannot read {}: {err}", args.file.display());
            return ExitCode::from(1);
        }
    };
    let rows = args.filter.apply(&entries);
    if rows.is_empty() {
        eprintln!("no mounts matched");
        return ExitCode::from(3);
    }
    print!("{}", filter::render(&rows, args.show_options));
    ExitCode::SUCCESS
}

#[cfg(test)]
mod tests {
    use super::*;

    fn argv(items: &[&str]) -> Vec<String> {
        items.iter().map(|item| item.to_string()).collect()
    }

    #[test]
    fn defaults_to_proc_mounts() {
        let args = parse_args(&argv(&[])).unwrap();
        assert_eq!(args.file, PathBuf::from("/proc/mounts"));
        assert!(!args.show_options);
    }

    #[test]
    fn reads_type_and_option() {
        let args = parse_args(&argv(&["--type", "ext4", "--option", "ro"])).unwrap();
        assert_eq!(args.filter.fstype.as_deref(), Some("ext4"));
        assert_eq!(args.filter.option.as_deref(), Some("ro"));
    }

    #[test]
    fn reads_source_prefix() {
        let args = parse_args(&argv(&["--source", "/dev/sd"])).unwrap();
        assert_eq!(args.filter.source_prefix.as_deref(), Some("/dev/sd"));
    }

    #[test]
    fn rejects_unknown_flag() {
        assert!(parse_args(&argv(&["--nope"])).is_err());
    }

    #[test]
    fn rejects_missing_value() {
        assert!(parse_args(&argv(&["--type"])).is_err());
        assert!(parse_args(&argv(&["--source"])).is_err());
    }
}
