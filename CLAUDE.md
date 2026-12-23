# Aturan proyek sys-cleaner

## Stack
- Rust (stable), crate sesuai tabel di ROADMAP.md. Jangan tambah crate lain tanpa bertanya.

## Cara kerja
- Kerjakan HANYA satu tahap per sesi, sesuai ROADMAP.md. Jangan lompat ke tahap berikutnya.
- Sebelum menulis kode, tampilkan rencana singkat dan tunggu persetujuanku.
- Setelah selesai tiap tahap: jalankan `cargo build`, `cargo test`, dan `cargo clippy`, lalu laporkan hasilnya.
- Commit ke git per tahap dengan pesan yang jelas, misalnya "Tahap 2: scanner".
- Catat keputusan dan kendala di LOG.md.
- Sebelum merencanakan atau menulis kode, baca CLAUDE.md dan ROADMAP.md dengan tool Read. Kutip baris yang relevan beserta nomor barisnya.

## Keamanan (wajib)
- Saat development, operasi hapus HANYA boleh dijalankan pada ./test_playground/. Jangan pernah menargetkan ~, /, /usr, atau C:\Windows.
- Gunakan `follow_links(false)` di walkdir. Sebelum menghapus, canonicalize path dan pastikan masih di dalam folder target.
- Jangan pakai `.unwrap()` atau `.expect()` untuk operasi I/O. Tangani semua Result dengan benar.
- Mode default penghapusan adalah trash. `--permanent` hanya setelah konfirmasi ulang.
- Jangan jalankan sudo, jangan mengubah file di luar folder proyek ini, dan jangan menambah izin akses baru.
- Test memakai `tempfile`, tidak menyentuh file asli sistem.

## Lingkup
- Tahap ini: Linux dan Windows. Android belum dikerjakan.