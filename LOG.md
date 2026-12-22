# Log Pengembangan sys-cleaner

## Tahap 1: Inisialisasi Proyek & CLI Dasar
**Tanggal:** 2026-12-22

### Selesai
- Struktur proyek dibuat dengan `Cargo.toml`, `.gitignore`, `src/main.rs`
- Dependensi: `clap` (4.5, fitur derive), `anyhow` (1.0)
- CLI parser dengan argumen:
  - `--path <DIR>` (wajib, tanpa default)
  - `--dry-run` (long-only, tanpa short flag)
  - `--days <NUM>` (long-only, tanpa short flag)
- Verifikasi: `cargo build`, `cargo test`, `cargo clippy` berhasil tanpa error/warning

### Keputusan
- `--path` wajib diisi, tidak ada default ke direktori saat ini (sesuai instruksi user)
- Short flag `-d` dihapus dari `dry_run` dan `days` untuk menghindari bentrok dengan `-p` (path)
- Hanya `--path` yang punya short flag `-p`, argumen lain long-only

### Kendala
- Bash tool timeout selama development, tidak bisa jalankan cargo command otomatis
- User menjalankan command manual dengan prefix `!`

### Status
✅ Tahap 1 selesai. Siap lanjut Tahap 2 (Scanner).

---

## Tahap 2: Mesin Pemindai & Kalkulasi Ukuran
**Tanggal:** 2026-12-22

### Keputusan
- Tambah `walkdir` dan `humansize` ke dependencies (sesuai ROADMAP.md)
- Tambah `tempfile = "3.8"` ke dev-dependencies (tercatat di ROADMAP.md Tahap 5 untuk unit test)
- Root path (depth 0) tidak pernah dicocokkan dengan pola target
- Jika `--path` berupa symlink, tolak dengan error jelas
- Symlink dilewati sepenuhnya: tidak dicatat, tidak dijelajahi
- Walk terpisah untuk folder target dengan `follow_links(false)` untuk hitung total ukuran file
- Error dari walk terpisah → `incomplete = true` pada ScanResult
- Pola target: `["target", "node_modules", "__pycache__", ".gradle", ".cache"]`

### Selesai
- Modul `src/scanner.rs` dengan fungsi `scan()` dan `scan_target_folder()`
- Struct `ScanResult { path, size, incomplete }`
- Unit test: verifikasi urutan descending, symlink diabaikan, permission handling
- Verifikasi: `cargo build`, `cargo test` (2 passed), `cargo clippy` berhasil

### Status
✅ Tahap 2 selesai. Siap lanjut Tahap 3 (Filter & Mode Simulasi).

---

## Tahap 3: Filter Cerdas & Mode Simulasi (`--dry-run`)
**Tanggal:** 2026-12-22

### Keputusan
- Tambah `indicatif` ke dependencies (sesuai tabel ROADMAP.md)
- Satu walk per target dengan `follow_links(false)` menghitung sekaligus total ukuran, `incomplete`, dan `last_modified` terbaru
- Cara menghitung ukuran per target dan output `(incomplete)` adalah keputusan desain implementasi Tahap 3, bukan spesifikasi dari ROADMAP.md
- Target kosong (`last_modified = None`) diabaikan saat `--days` aktif
- Mtime di masa depan dihitung sebagai 0 hari (tidak panic)
- Umur hari dibulatkan ke bawah; target ditampilkan jika `umur > N` dan diabaikan jika `umur <= N`
- `scan()` tidak punya parameter `dry_run`; `--dry-run` hanya memengaruhi output di `main.rs`
- Spinner `indicatif` dihentikan dan dibersihkan (`finish_and_clear`) sebelum mencetak ringkasan

### Selesai
- `src/scanner.rs`: filter `--days`, `last_modified`, `format_size` (humansize), `print_summary`, dan unit test
- `src/main.rs`: integrasi `scan()`, spinner `indicatif`, dan `print_summary()`
- Unit test baru: filter `--days`, tanpa `--days`, verifikasi dry-run tidak menghapus file

### Status
✅ Tahap 3 selesai. Siap lanjut Tahap 4a (Penghapusan Interaktif).

---

## Tahap 4a: Penghapusan Interaktif & Validasi Keamanan
**Tanggal:** 2026-12-22

### Keputusan
- Tambah `dialoguer` ke dependencies (sesuai tabel ROADMAP.md)
- `freed_space` dalam `CleanupReport` adalah perkiraan dari ukuran saat scan (`item.size`), bukan ukuran aktual setelah penghapusan
- Mode trash ditunda ke Tahap 4b (bukan dibatalkan)
- `execute()` tidak punya parameter `confirmed`; konfirmasi ada di `main.rs`
- Validasi keamanan:
  - Cek metadata symlink dulu dengan `fs::symlink_metadata`
  - Jika symlink → "outside_target_path"
  - `canonicalize` item dan target, validasi `canon_item.starts_with(canon_target) && canon_item != canon_target`
  - Item gagal: empat alasan: "outside_target_path", "permission_denied", "io_error", "item_not_found"
- `MultiSelect::interact()` mengembalikan `Vec<usize>`; ambil `results[i].clone()` untuk dikirim ke `execute`
- Tes unit dalam `#[cfg(test)] mod tests` di `cleaner.rs`, bukan folder `tests/`

### Selesai
- `src/cleaner.rs`: `CleanupReport`, `execute()` dengan validasi keamanan lengkap
- `src/main.rs`: integrasi `MultiSelect`, panggil `cleaner::execute()`, tampilkan laporan
  - Tambahan: field `--permanent`, gerbang mode trash, dua konfirmasi (`Confirm`) sebelum `execute()`
  - Konfirmasi pertama: "Hapus N item? (ini akan menghapus data)"
  - Konfirmasi kedua: "Konfirmasi: hapus permanen (tanpa trash)?"
  - Jika tidak `--permanent` dan tidak `--dry-run`: tampilkan pesan mode trash belum tersedia, return tanpa MultiSelect
- Enam tes unit di `cleaner.rs` dengan `tempfile::TempDir`:
  1. Sibling di luar target → "outside_target_path"
  2. Sibling dengan awalan sama (target_backup/) → "outside_target_path"
  3. Item sama dengan target → "outside_target_path"
  4. Pilih `target/sub/`, `target/keep/` tidak dipilih → sub terhapus, keep tetap ada
  5. List item kosong → report kosong
  6. Symlink di dalam target (unix-only) → "outside_target_path", symlink dan targetnya tetap ada
