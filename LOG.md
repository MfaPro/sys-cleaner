# sys-cleaner Development Log

## Phase 1: Project Initialization & Basic CLI
**Date:** 2026-12-22

### Completed
- Created project structure with `Cargo.toml`, `.gitignore`, `src/main.rs`
- Dependencies: `clap` (4.5, derive feature), `anyhow` (1.0)
- CLI parser with arguments:
  - `--path <DIR>` (required, no default)
  - `--dry-run` (long-only, no short flag)
  - `--days <NUM>` (long-only, no short flag)
- Verification: `cargo build`, `cargo test`, `cargo clippy` succeeded with no errors/warnings

### Decisions
- `--path` is required, with no default to the current directory (per user instruction)
- Short flag `-d` removed from `dry_run` and `days` to avoid conflict with `-p` (path)
- Only `--path` has short flag `-p`; other arguments are long-only

### Issues
- Bash tool timed out during development; unable to run cargo commands automatically
- User ran commands manually with prefix `!`

### Status
✅ Phase 1 complete. Ready to proceed to Phase 2 (Scanner).

---

## Phase 2: Scanner Engine & Size Calculation
**Date:** 2026-12-22

### Decisions
- Added `walkdir` and `humansize` to dependencies (per ROADMAP.md)
- Added `tempfile = "3.8"` to dev-dependencies (noted in ROADMAP.md Phase 5 for unit tests)
- Root path (depth 0) is never matched against target patterns
- If `--path` is a symlink, reject with a clear error
- Symlinks are skipped completely: not recorded, not traversed
- Separate walk for target folders with `follow_links(false)` to compute total file size
- Errors from the separate walk → `incomplete = true` on ScanResult
- Target patterns: `["target", "node_modules", "__pycache__", ".gradle", ".cache"]`

### Completed
- `src/scanner.rs` module with `scan()` and `scan_target_folder()` functions
- Struct `ScanResult { path, size, incomplete }`
- Unit tests: verify descending order, symlinks ignored, permission handling
- Verification: `cargo build`, `cargo test` (2 passed), `cargo clippy` succeeded

### Status
✅ Phase 2 complete. Ready to proceed to Phase 3 (Filter & Simulation Mode).

---

## Phase 3: Smart Filtering & Simulation Mode (`--dry-run`)
**Date:** 2026-12-22

### Decisions
- Added `indicatif` to dependencies (per ROADMAP.md table)
- Single walk per target with `follow_links(false)` computes total size, `incomplete`, and latest `last_modified` all at once
- How size per target is calculated and the `(incomplete)` output are Phase 3 implementation design decisions, not specifications from ROADMAP.md
- Empty targets (`last_modified = None`) are ignored when `--days` is active
- Future mtime is counted as 0 days (does not panic)
- Age in days is rounded down; targets are shown if `age > N` and ignored if `age <= N`
- `scan()` has no `dry_run` parameter; `--dry-run` only affects output in `main.rs`
- `indicatif` spinner is stopped and cleared (`finish_and_clear`) before printing the summary

### Completed
- `src/scanner.rs`: `--days` filter, `last_modified`, `format_size` (humansize), `print_summary`, and unit tests
- `src/main.rs`: `scan()` integration, `indicatif` spinner, and `print_summary()`
- New unit tests: `--days` filter, without `--days`, verify dry-run does not delete files

### Status
✅ Phase 3 complete. Ready to proceed to Phase 4a (Interactive Deletion).

---

## Phase 4a: Interactive Deletion & Safety Validation
**Date:** 2026-12-22

### Decisions
- Added `dialoguer` to dependencies (per ROADMAP.md table)
- `freed_space` in `CleanupReport` is an estimate from the size at scan time (`item.size`), not the actual size after deletion
- Trash mode deferred to Phase 4b (not cancelled)
- `execute()` has no `confirmed` parameter; confirmation is in `main.rs`
- Safety validation:
  - Check symlink metadata first with `fs::symlink_metadata`
  - If symlink → "outside_target_path"
  - `canonicalize` item and target, validate `canon_item.starts_with(canon_target) && canon_item != canon_target`
  - Failed items: four reasons: "outside_target_path", "permission_denied", "io_error", "item_not_found"
- `MultiSelect::interact()` returns `Vec<usize>`; take `results[i].clone()` to pass to `execute`
- Unit tests in `#[cfg(test)] mod tests` inside `cleaner.rs`, not in a `tests/` folder

### Completed
- `src/cleaner.rs`: `CleanupReport`, `execute()` with full safety validation
- `src/main.rs`: `MultiSelect` integration, call `cleaner::execute()`, display report
  - Additions: `--permanent` field, trash mode gate, two confirmations (`Confirm`) before `execute()`
  - First confirmation: "Hapus N item? (ini akan menghapus data)"
  - Second confirmation: "Konfirmasi: hapus permanen (tanpa trash)?"
  - If neither `--permanent` nor `--dry-run`: display message that trash mode is not yet available, return without MultiSelect
- Six unit tests in `cleaner.rs` with `tempfile::TempDir`:
  1. Sibling outside target → "outside_target_path"
  2. Sibling with same prefix (target_backup/) → "outside_target_path"
  3. Item equal to target → "outside_target_path"
  4. Select `target/sub/`, `target/keep/` not selected → sub deleted, keep remains
  5. Empty item list → empty report
  6. Symlink inside target (unix-only) → "outside_target_path", symlink and its target remain

---

## Phase 4b: Deletion via Trash (Replaces Plan 4a)
**Date:** 2026-12-22

### Decisions
- **Trash only**: deletion mode only moves items to Trash using crate `trash = "5.4"` (`trash::delete(&canon_item)`).
- **`--permanent` removed**: the `--permanent` flag in `Args` and permanent deletion logic in `cleaner::execute` were removed for safety (per CLAUDE.md:18 rule that the default mode is trash, and to reduce risk of irreversible data loss).
- **Single confirmation**: because the operation only moves items to trash (reversible), the double confirmation was replaced with a single `dialoguer::Confirm`: `"Pindahkan N item ke trash?"`. If No, display `"Dibatalkan."` and exit.
- **`trash::Error` mapping**:
  - `trash::Error::Os { code: 13, .. }` → `"permission_denied"` (Linux/EACCES-specific, best estimate; `Error::FileSystem` variant on the freedesktop backend and other errors fall into `"io_error"`).
  - Four failure reasons preserved: `outside_target_path`, `permission_denied`, `io_error`, `item_not_found`.
- **`freed_space`**: still calculated from `item.size` for items successfully moved to trash; this value is an estimate from the size at scan time, not physical disk space immediately freed until Trash is emptied.
- **No automated tests call `trash::delete`**: all unit tests in `cleaner.rs` stop at path validation so they never touch the user's real Trash.

### Completed
- `Cargo.toml`: added `trash = "5.4"` (already listed in `ROADMAP.md`)
- `src/main.rs`: removed `--permanent`, removed trash placeholder, changed confirmation to a single prompt (`"Pindahkan N item ke trash?"`)
- `src/cleaner.rs`: replaced permanent deletion with `trash::delete(&canon_item)`, added `map_trash_error()`, removed `test_selective_deletion` (5 validation tests kept)

### Manual Test Steps (must be run in local environment)
1. Prepare a test directory `./test_playground/` containing dummy target folders (for example `./test_playground/cache_dummy/node_modules/file.txt`).
2. Run: `cargo run -- --path ./test_playground`
3. Select an item via `MultiSelect`, press Enter, then answer Yes to `"Pindahkan 1 item ke trash?"`.
4. Verify the folder disappears from `./test_playground/` and appears in `~/.local/share/Trash/files/`.
5. Open the file manager, go to Trash, and restore one item to confirm the freedesktop Trash metadata (`.trashinfo`) is valid and the item returns to its original location.

## Phase 5: Configuration & Whitelist

- Phase 5a: config module (load and validate whitelist and custom_targets).
- Phase 5b: WhitelistChecker, with whitelist entry validation (reject absolute paths and "..").
- Phase 5c: scan signature accepts &Config. Path is canonicalized once in main.
- Phase 5c-2: whitelist is skipped in scan() with skip_current_dir, before target pattern matching. End-to-end test: test_scan_skips_whitelisted_nested_folder.
- Phase 5d: config loaded from ~/.config/sys-cleaner/config.toml in main. custom_targets merged with PATTERNS in scan(). Test: test_scan_detects_custom_target.
- Rayon: DEFERRED. Test dataset of 2000 files took only about 20 ms, too small to evaluate parallelization. Will retry with around 20,000 files. If the difference is below 20%, it will not be used.
- Config: if ~/.config/sys-cleaner/config.toml does not exist, the program uses defaults.

### Phase 4b Manual Test Results (2026-12-23)
- Deletion to Trash: old/target moved, item appeared in ~/.local/share/Trash/files/.
- Restore from file manager: a.bin returned to test_playground/old/target/.
- Unselected folder (new/target/b.bin) remained intact.
- Empty selection: program exited immediately without confirmation.

### Real System Test (2026-12-23)
- Dry-run in ~/sys-cleaner: detected target/ (828.78 MiB) and test_playground item. Nothing was deleted.
- Cancellation (answer "no"): program stopped with "Dibatalkan.", target/ remained intact.
- Move to Trash (answer "yes"): exactly 1 item (~/sys-cleaner/target) moved to ~/.local/share/Trash/files/. test_playground remained intact.
- Rebuild afterwards succeeded, target/ recreated by cargo.
- Not yet tested: Windows and Android.

### Windows Test (2026-12-23)
- Toolchain: stable-x86_64-pc-windows-gnu with WinLibs linker (MinGW). MSVC was not used.
- Bug: canonicalize() on Windows adds the \\?\ prefix, causing strip_prefix in WhitelistChecker to fail and whitelist to silently stop working. Fixed by canonicalizing root before WalkDir and in tests.
- Permission test (PermissionsExt) only runs on Unix, gated with #[cfg(unix)].
- Result: 17 of 17 tests passed on Windows and Linux.

- Final cross-platform result: Linux 19 of 19 tests passed. Windows 17 of 17 tests passed. The 2-test difference is because test_scanner_with_multiple_targets and test_scan_detects_custom_target use #[cfg(unix)] on the permission test side, and Windows does not run tests that depend on Unix permissions.
