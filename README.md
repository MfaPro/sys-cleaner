# sys-cleaner

A Rust CLI that scans for build and cache folders (`target`, `node_modules`, `__pycache__`, `.gradle`, `.cache`) and moves them to the Trash.

> **Status:** Early version. Tested on Linux (Arch) and Windows (MinGW/GNU). Android is coming soon.

---

## How it works

1. **Scan.** The program walks the folders inside `--path`. Folders whose names match a target pattern are recorded with the total size of their contents. The contents of a target folder are not scanned further.
2. **Filter.** With `--days N`, folders modified less than N days ago are skipped. Folders listed in `whitelist` are skipped entirely.
3. **Select.** You pick items from the list (Space to select, Enter to continue).
4. **Confirm.** The program asks once: "Move N items to trash?". Answer `n` to cancel.
5. **Move to Trash.** Items are moved to the system trash, not permanently deleted. You can restore them from your file manager.

Safeguards that are always active:
- Symlinks are never followed or moved.
- Items must be inside `--path`. The root folder is never moved.
- Deletion only goes through the Trash. There is no permanent-delete option.

---

## Requirements

- Rust (stable). Install from https://rustup.rs
- Git (to clone the repository)

**Linux (Arch):**
```sh
sudo pacman -S rustup git
rustup default stable
```

**Windows:**
1. Install Git from https://git-scm.com
2. Install Rust from https://rustup.rs
3. This project uses the GNU toolchain (MinGW). See "Windows notes" below.

---

## Installation

```sh
git clone https://github.com/MfaPro/sys-cleaner.git
cd sys-cleaner
cargo build --release
```

The binary is at `target/release/sys-cleaner` (Linux) or `target\release\sys-cleaner.exe` (Windows).

---

## Usage

### 1. Dry run first (safe, deletes nothing)

```sh
cargo run -- --path /path/to/project --dry-run
```

The program only shows the list of targets and their sizes.

### 2. Move to Trash

```sh
cargo run -- --path /path/to/project
```

Select items with Space, press Enter, then answer `y` at the confirmation.

### Options

| Option | Description |
|---|---|
| `--path <DIR>` | Folder to scan (required) |
| `--dry-run` | Only show targets, do not move anything |
| `--days <N>` | Only show targets modified more than N days ago |

### Linux examples

```sh
cargo run -- --path ~/project --dry-run
cargo run -- --path ~/project --days 30
```

### Windows examples (PowerShell)

```powershell
cargo run -- --path C:\project --dry-run
cargo run -- --path C:\project --days 30
```

---

## Configuration (optional)

Create a `config.toml` file at:
- Linux: `~/.config/sys-cleaner/config.toml`
- Windows: `%USERPROFILE%\.config\sys-cleaner\config.toml`

Example:

```toml
# Folders (relative to --path) that must never be touched
whitelist = ["backup/critical", "important-docs"]

# Extra folder names to treat as targets
custom_targets = ["dist", "build"]
```

Rules:
- `whitelist` entries must be relative. They cannot start with `/` or contain `..`.
- `custom_targets` entries are folder names only. They cannot contain `/` or `..`.
- If the file does not exist, the defaults are used.

---

## Windows notes

- This program uses the GNU toolchain (MinGW), not MSVC, so Visual Studio is not required.
- Paths on Windows are processed with `canonicalize()`, and whitelist handling has been tested for this.
- Tests that depend on Unix permissions (`chmod`) are skipped on Windows.

---

## Not supported yet

- **Android:** coming soon. Android system caches work differently and need their own design.
- **System caches** such as `~/.cache/chromium` or `%LOCALAPPDATA%\Temp`: the program only matches folder names from the pattern list, so system caches are not detected.
- **Parallel scanning (rayon):** postponed, see `LOG.md`.

---

## Warnings

- Always run `--dry-run` first, especially in folders you do not know well.
- Use `whitelist` for folders that must never be touched.
- Do not run it on system folders.
- This software is provided "as is" (see [LICENSE](LICENSE)). The author is not responsible for data loss.

---

## License

MIT. See [LICENSE](LICENSE).