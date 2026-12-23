# sys-cleaner

A Rust CLI that scans for build and cache folders (`target`, `node_modules`, `__pycache__`, `.gradle`, `.cache`) and moves them to the Trash.

## Usage

```sh
# 1. Dry run first. Nothing is deleted.
cargo run -- --path /path/to/project --dry-run

# 2. Select items, then confirm to move them to the Trash.
cargo run -- --path /path/to/project
```

Other options:
- `--days N`: only show targets not modified in the last N days.
- Optional config at `~/.config/sys-cleaner/config.toml` for `whitelist` and `custom_targets`.

## Warning

- The program moves folders to the Trash. Always run `--dry-run` first.
- Use `whitelist` for folders that must never be touched.
- Do not run it on system folders or on folders whose contents you do not recognize.
- This software is provided "as is" (see LICENSE). The author is not responsible for lost data.

## Status

- Tested on Linux (Arch).
- Not yet tested on Windows or Android.

## License

MIT. See [LICENSE](LICENSE).