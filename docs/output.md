# Output format

Rows are rendered as three fixed columns, padded to the widest value in the
result set, with two spaces between columns.

- `SOURCE` is the device or server as written by the kernel, with octal
  escapes decoded.
- `TARGET` is the mount point.
- `TYPE` is the filesystem name from the third field.
- `OPTIONS` is only printed when `--options` is passed.

The header is always printed, even when a single row matches. Nothing is
written to stdout when no row matches; the message goes to stderr and the
process exits with code 3.
