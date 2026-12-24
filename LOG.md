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

---

## Tahap 4b: Penghapusan via Trash (Ganti Rencana 4a)
**Tanggal:** 2026-12-22

### Keputusan
- **Trash saja**: mode penghapusan hanya memindahkan ke Trash menggunakan crate `trash = "5.4"` (`trash::delete(&canon_item)`).
- **`--permanent` dihapus**: flag `--permanent` di `Args` dan logika penghapusan permanen di `cleaner::execute` dihapus demi keamanan (sesuai aturan CLAUDE.md:18 bahwa mode default adalah trash, dan mengurangi risiko kehilangan data tak terbalikkan).
- **Konfirmasi satu kali**: karena operasi hanya memindahkan ke trash (dapat dipulihkan), konfirmasi ganda diganti menjadi satu `dialoguer::Confirm`: `"Pindahkan N item ke trash?"`. Jika No, tampilkan `"Dibatalkan."` dan keluar.
- **Mapping error `trash::Error`**:
  - `trash::Error::Os { code: 13, .. }` → `"permission_denied"` (spesifik Linux/EACCES, perkiraan; varian `Error::FileSystem` pada freedesktop backend dan error lain jatuh ke `"io_error"`).
  - Empat alasan gagal tetap dipertahankan: `outside_target_path`, `permission_denied`, `io_error`, `item_not_found`.
- **`freed_space`**: tetap dihitung dari `item.size` untuk item yang berhasil dipindah ke trash; nilai ini adalah perkiraan dari ukuran saat scan, bukan ruang fisik yang langsung dikosongkan di disk sampai Trash dikosongkan.
- **Tidak ada tes otomatis yang memanggil `trash::delete`**: semua unit test di `cleaner.rs` berhenti pada validasi path agar tidak menyentuh Trash asli pengguna.

### Selesai
- `Cargo.toml`: tambah `trash = "5.4"` (sudah tercantum di `ROADMAP.md`)
- `src/main.rs`: hapus `--permanent`, hapus placeholder trash, ubah konfirmasi menjadi satu kali (`"Pindahkan N item ke trash?"`)
- `src/cleaner.rs`: ganti hapus permanen dengan `trash::delete(&canon_item)`, tambah `map_trash_error()`, hapus `test_selective_deletion` (5 tes validasi tetap dipertahankan)

### Langkah Tes Manual (wajib dijalankan di lingkungan lokal)
1. Siapkan direktori pengujian `./test_playground/` berisi folder target dummy (misalnya `./test_playground/cache_dummy/node_modules/file.txt`).
2. Jalankan: `cargo run -- --path ./test_playground`
3. Pilih item via `MultiSelect`, tekan Enter, lalu jawab Yes pada `"Pindahkan 1 item ke trash?"`.
4. Verifikasi folder hilang dari `./test_playground/` dan muncul di `~/.local/share/Trash/files/`.
5. Buka file manager, masuk ke Trash, dan pulihkan satu item untuk memastikan metadata freedesktop Trash (`.trashinfo`) valid dan item kembali ke lokasi semula.

## Tahap 5: Konfigurasi & Whitelist

- Tahap 5a: modul config (load dan validasi whitelist dan custom_targets).
- Tahap 5b: WhitelistChecker, dengan validasi entri whitelist (tolak absolut dan "..").
- Tahap 5c: signature scan menerima &Config. Path di-canonicalize sekali di main.
- Tahap 5c-2: whitelist dilewati di scan() dengan skip_current_dir, sebelum pencocokan pola target. Tes end-to-end: test_scan_skips_whitelisted_nested_folder.
- Tahap 5d: config dimuat dari ~/.config/sys-cleaner/config.toml di main. custom_targets digabung dengan PATTERNS di scan(). Tes: test_scan_detects_custom_target.
- Rayon: DITUNDA. Data uji 2000 file hanya sekitar 20 ms, terlalu kecil untuk menilai paralelisasi. Akan dicoba lagi dengan data sekitar 20.000 file. Jika selisihnya di bawah 20%, tidak dipakai.
- Config: jika ~/.config/sys-cleaner/config.toml tidak ada, program memakai default.

### Hasil Tes Manual Tahap 4b (2026-12-23)
- Penghapusan ke Trash: old/target terpindah, item muncul di ~/.local/share/Trash/files/.
- Pemulihan dari file manager: a.bin kembali ke test_playground/old/target/.
- Folder yang tidak dipilih (new/target/b.bin) tetap utuh.
- Pilihan kosong: program langsung selesai tanpa konfirmasi.

### Tes Sistem Asli (2026-12-23)
- Dry-run di ~/sys-cleaner: mendeteksi target/ (828,78 MiB) dan item test_playground. Tidak ada yang dihapus.
- Pembatalan (jawaban "no"): program berhenti dengan "Dibatalkan.", target/ tetap utuh.
- Pemindahan ke Trash (jawaban "yes"): tepat 1 item (~/sys-cleaner/target) pindah ke ~/.local/share/Trash/files/. test_playground tetap utuh.
- Build ulang setelahnya berhasil, target/ dibuat kembali oleh cargo.
- Belum diuji: Windows dan Android.

### Tes Windows (2026-12-23)
- Toolchain: stable-x86_64-pc-windows-gnu dengan linker WinLibs (MinGW). MSVC tidak dipakai.
- Bug: canonicalize() di Windows menambah prefix \\?\, sehingga strip_prefix pada WhitelistChecker gagal dan whitelist diam-diam tidak berfungsi. Diperbaiki dengan canonicalize root sebelum WalkDir dan di tes.
- Tes permission (PermissionsExt) hanya berjalan di Unix, dikunci dengan #[cfg(unix)].
- Hasil: 17 dari 17 tes lulus di Windows dan Linux.

- Hasil akhir lintas platform: Linux 19 dari 19 tes lulus. Windows 17 dari 17 tes lulus. Selisih 2 tes karena test_scanner_with_multiple_targets dan test_scan_detects_custom_target memakai #[cfg(unix)] di sisi tes permission, dan Windows tidak menjalankan tes yang bergantung pada izin Unix.