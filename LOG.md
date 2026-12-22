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
