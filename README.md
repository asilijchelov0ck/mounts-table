# mounts-table

A small reader for the Linux mount table. It parses `/proc/mounts`, drops the
pseudo filesystems nobody wants to see, and prints the rest as an aligned
table. Filters work on filesystem type, mount options, and source prefix.

## Quick start

```
cargo run --quiet -- --type ext4
```

```
SOURCE     TARGET  TYPE
/dev/sda1  /       ext4
/dev/sda2  /home   ext4
```

Saved tables work the same way:

```
cargo run --quiet -- --file /tmp/mounts.saved --type xfs --options
```

## Flags

| Flag | Value | Default | Meaning |
| --- | --- | --- | --- |
| `--type` | filesystem type | any | keep rows whose type matches exactly |
| `--option` | option name | any | keep rows mounted with that option |
| `--source` | prefix | any | keep rows whose source starts with the prefix |
| `--all` | none | off | include proc, sysfs, tmpfs, cgroup2, devpts |
| `--options` | none | off | append the raw option string to each row |
| `--file` | path | `/proc/mounts` | read a saved table instead of the live one |
| `--help` | none | | print usage |

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | at least one row printed |
| 1 | the table file could not be read |
| 2 | bad flag or missing value |
| 3 | filters matched nothing |

## Notes

Octal escapes such as `\040` are decoded before rendering, so a mount point
with a space shows up as a space. Lines that are blank, start with `#`, or
carry fewer than four fields are skipped silently. Column padding is measured
in characters, not bytes.

## Tests

```
cargo test
```

The parsing and filtering logic is covered by unit tests that live next to the
code in `src/mounts.rs`, `src/filter.rs`, and `src/main.rs`.
