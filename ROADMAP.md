# Development Roadmap: `sys-cleaner` (Rust CLI)

This document provides step-by-step guidance for building a system cache and trash file utility CLI using the **Rust** programming language. This project is designed with incremental stages from fundamentals to production-ready safe use in both Linux and Windows environments.

---

## 🎯 Project Goals
- Build a fast, safe, and memory-efficient CLI utility for scanning and cleaning system trash or development build leftovers (`target/`, `node_modules/`, `.cache/`, `%TEMP%`).
- Practice core Rust concepts: *Ownership & Borrowing*, *Error Handling* (`Result`, `Option`, `anyhow`), *Filesystem manipulation*, simple concurrency, and building interactive CLI interfaces.

---

## 📦 Prerequisites & Main Crate List

Add the following dependencies to `Cargo.toml` according to the development stages:

| Crate | Purpose |
| :--- | :--- |
| `clap` (derive feature) | CLI argument and flag parsing (`--scan`, `--clean`, `--dry-run`, `--days`) |
| `walkdir` | Recursively traverse directories and subdirectories |
| `humansize` | Convert raw bytes to human-readable format (`1.24 GB`, `450 MB`) |
| `indicatif` | Display progress bars and spinners during scan operations |
| `dialoguer` | Build interactive menus (multi-select checklist & confirmation) in terminal |
| `trash` | Move files/folders to OS Recycle Bin / Trash (safer than permanent deletion) |
| `rayon` | Parallel directory scanning to improve performance |
| `anyhow` / `thiserror` | Refined error handling and reporting |

---

## 🗺️ Development Stages (Milestones)

### Phase 1: Project Initialization & Basic CLI
**Learning Focus:** Cargo project structure, CLI argument parsing, and basic data types.
- [ ] Initialize a new project with `cargo new sys-cleaner`.
- [ ] Add `clap` to `Cargo.toml` and define basic argument structure:
  - `--path <DIR>`: Target directory to scan (defaults to current directory or standard cache folder).
  - `--dry-run`: Simulation mode that does not delete any files.
  - `--days <NUMBER>`: Minimum age filter for file/folder modifications.
- [ ] Ensure the application can display help message (`--help`) and correctly read user input.

### Phase 2: Scanner Engine & Size Calculation
**Learning Focus:** Filesystem iteration, *error handling* (`PermissionDenied`), and recursive size calculation.
- [ ] Create `src/scanner.rs` module using `walkdir`.
- [ ] Define a list of common trash target patterns:
  - **Developer Cache:** `target/` (Rust), `node_modules/` (Node.js), `__pycache__/` (Python), `.gradle/`.
  - **System/User Cache:** `~/.cache/` (Linux) or `%LOCALAPPDATA%\Temp` (Windows).
- [ ] Compute total size in bytes for each found target folder/file.
- [ ] Handle permission access errors (`std::io::ErrorKind::PermissionDenied`) by skipping locked folders without causing the program to panic.
- [ ] Format scan results using `humansize` and sort from largest to smallest.

### Phase 3: Smart Filtering & Simulation Mode (`--dry-run`)
**Learning Focus:** Time metadata manipulation (`SystemTime`), iterator filtering, and operation safety.
- [ ] Read `modified()` metadata on file/directory to calculate days since last accessed/modified.
- [ ] Implement `--days` filter to prevent accidentally deleting active project caches while working.
- [ ] Make `--dry-run` a safe behavior for displaying a summary of target list along with total storage that *will* be saved.
- [ ] Add a spinner or progress bar using `indicatif` during the scan.

### Phase 4: Interactive Deletion & Move to Trash
**Learning Focus:** Terminal interaction, state management, and safe deletion operations.
- [ ] Create `src/cleaner.rs` module.
- [ ] Use `dialoguer::MultiSelect` so users can select which folders to clean using arrow and space keys.
- [ ] Support two deletion modes:
  - **Default (Safe):** Move to system Trash using the `trash` crate.
  - **Permanent (`--permanent`):** Delete directly using `std::fs::remove_dir_all` / `std::fs::remove_file` after a second confirmation (`dialoguer::Confirm`).
- [ ] Display an final report containing the number of cleaned items, total free space, and a list of failed deletion items (if any).

### Phase 5: Performance Optimization & Advanced Configuration
**Learning Focus:** Data concurrency and user configuration management.
- [ ] Use `rayon` to scan multiple subdirectories in parallel for faster processing on large storage.
- [ ] Add optional configuration file support (for example `config.toml` at `~/.config/sys-cleaner/config.toml`) so users can store a whitelist (folders that must not be touched) and a custom target list.
- [ ] Add unit tests (`tempfile` crate) using temporary directories to ensure scanning and deletion logic runs accurately without touching the actual system files.

---

## 🏗️ Project Directory Structure

```text
sys-cleaner/
├── Cargo.toml
├── README.md
└── src/
    ├── main.rs         # Entry point, CLI parsing (clap), and orchestration
    ├── config.rs       # Default target list, whitelist, and configuration reader
    ├── scanner.rs      # walkdir logic, file age filter, and size calculation
    └── cleaner.rs      # Interactive menu (dialoguer) and safe deletion execution
```

---

## 🛡️ Mandatory Safety Rules During Development
1. **Do not test directly on the main system directory (`/`, `/usr`, `C:\Windows`) during development stages.** Always create a dedicated dummy test folder (for example `./test_playground/`).
2. **Avoid following symbolic links** (`follow_links(false)` on `walkdir`) so the application does not exit the target directory and delete the contents of the folder that are linked.
3. **Always handle `Result` explicitly**—avoid using `.unwrap()` on disk I/O operations.

## New Notes:
- Can be implemented on:
  - **Windows**
  - **Linux**
  - **Android (Coming Soon)**
