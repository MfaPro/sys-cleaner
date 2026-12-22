# Roadmap Pengembangan: `sys-cleaner` (Rust CLI)

Dokumen ini berisi panduan langkah demi langkah untuk membangun aplikasi CLI pembersih *cache* dan file sampah sistem menggunakan bahasa pemrograman **Rust**. Proyek ini dirancang bertahap dari dasar hingga siap digunakan secara aman di lingkungan Linux maupun Windows.

---

## 🎯 Tujuan Proyek
- Membangun utilitas CLI yang cepat, aman, dan hemat memori untuk memindai serta membersihkan file sampah sistem maupun sisa *build* pengembangan (`target/`, `node_modules/`, `.cache/`, `%TEMP%`).
- Mempraktikkan konsep inti Rust: *Ownership & Borrowing*, *Error Handling* (`Result`, `Option`, `anyhow`), manipulasi *Filesystem*, konkurensi sederhana, dan pembuatan antarmuka CLI interaktif.

---

## 📦 Persiapan & Daftar Crate Utama

Tambahkan dependensi berikut ke dalam file `Cargo.toml` sesuai tahapan pengerjaan:

| Crate | Kegunaan |
| :--- | :--- |
| `clap` (fitur `derive`) | Parsing argumen dan *flag* CLI (`--scan`, `--clean`, `--dry-run`, `--days`) |
| `walkdir` | Menelusuri direktori dan sub-direktori secara rekursif |
| `humansize` | Mengonversi ukuran *byte* mentah menjadi format terbaca (`1.24 GB`, `450 MB`) |
| `indicatif` | Menampilkan *progress bar* dan *spinner* saat proses pemindaian |
| `dialoguer` | Membuat menu interaktif (*multi-select checklist* & konfirmasi) di terminal |
| `trash` | Memindahkan file/folder ke *Recycle Bin* / *Trash* OS (lebih aman dari hapus permanen) |
| `rayon` | Paralelisasi pemindaian direktori untuk meningkatkan kecepatan |
| `anyhow` / `thiserror` | Penanganan dan pelaporan *error* yang rapi |

---

## 🗺️ Tahapan Pengerjaan (Milestones)

### Tahap 1: Inisialisasi Proyek & CLI Dasar
**Fokus Belajar:** Struktur proyek Cargo, parsing argumen CLI, dan tipe data dasar.
- [ ] Inisialisasi proyek baru dengan `cargo new sys-cleaner`.
- [ ] Tambahkan `clap` ke `Cargo.toml` dan definisikan struktur argumen dasar:
  - `--path <DIR>`: Direktori target pemindaian (default ke direktori saat ini atau folder *cache* standar).
  - `--dry-run`: Mode simulasi tanpa menghapus file apa pun.
  - `--days <ANGKA>`: Filter minimal umur file/folder yang tidak dimodifikasi.
- [ ] Pastikan aplikasi dapat menampilkan pesan bantuan (`--help`) dan membaca input pengguna dengan benar.

### Tahap 2: Mesin Pemindai (*Scanner*) & Kalkulasi Ukuran
**Fokus Belajar:** Iterasi *filesystem*, *error handling* (`PermissionDenied`), dan perhitungan ukuran rekursif.
- [ ] Buat modul `src/scanner.rs` menggunakan `walkdir`.
- [ ] Tentukan daftar pola target sampah umum:
  - **Developer Cache:** `target/` (Rust), `node_modules/` (Node.js), `__pycache__/` (Python), `.gradle/`.
  - **System/User Cache:** `~/.cache/` (Linux) atau `%LOCALAPPDATA%\Temp` (Windows).
- [ ] Hitung total ukuran dalam *byte* untuk setiap folder/file target yang ditemukan.
- [ ] Tangani *error* izin akses (`std::io::ErrorKind::PermissionDenied`) dengan melewati folder terkunci tanpa membuat program *panic*.
- [ ] Format hasil pemindaian menggunakan `humansize` dan urutkan dari ukuran terbesar ke terkecil.

### Tahap 3: Filter Cerdas & Mode Simulasi (`--dry-run`)
**Fokus Belajar:** Manipulasi metadata waktu (`SystemTime`), *filtering* iterator, dan keamanan operasi.
- [ ] Baca metadata `modified()` pada file/direktori untuk menghitung selisih hari sejak terakhir diakses/diubah.
- [ ] Implementasikan filter `--days` agar pengguna tidak tidak sengaja menghapus *cache* proyek yang sedang aktif dikerjakan.
- [ ] Jadikan `--dry-run` sebagai perilaku aman untuk menampilkan ringkasan daftar target beserta total ruang penyimpanan yang *akan* dihemat.
- [ ] Tambahkan *spinner* atau *progress bar* menggunakan `indicatif` selama pemindaian berlangsung.

### Tahap 4: Penghapusan Interaktif & Pemindahan ke Trash
**Fokus Belajar:** Interaksi terminal, manajemen *state*, dan operasi penghapusan aman.
- [ ] Buat modul `src/cleaner.rs`.
- [ ] Gunakan `dialoguer::MultiSelect` agar pengguna dapat memilih folder mana saja yang ingin dibersihkan menggunakan tombol panah dan spasi.
- [ ] Sediakan dua mode penghapusan:
  - **Default (Aman):** Pindahkan ke *Trash* sistem menggunakan crate `trash`.
  - **Permanen (`--permanent`):** Hapus langsung menggunakan `std::fs::remove_dir_all` / `std::fs::remove_file` setelah konfirmasi ulang (`dialoguer::Confirm`).
- [ ] Tampilkan laporan akhir berisi jumlah item yang dibersihkan, total ruang yang berhasil dibebaskan, serta daftar item yang gagal dihapus (jika ada).

### Tahap 5: Optimasi Performa & Konfigurasi Lanjutan
**Fokus Belajar:** Konkurensi data dan manajemen konfigurasi pengguna.
- [ ] Gunakan `rayon` untuk memindai beberapa sub-direktori secara paralel guna mempercepat proses pada penyimpanan besar.
- [ ] Tambahkan dukungan file konfigurasi opsional (misalnya `config.toml` di `~/.config/sys-cleaner/config.toml`) agar pengguna bisa menyimpan daftar *whitelist* (folder yang tidak boleh disentuh) dan daftar target kustom.
- [ ] Tambahkan pengujian unit (*unit test*) menggunakan direktori sementara (`tempfile` crate) untuk memastikan logika pemindaian dan penghapusan berjalan akurat tanpa menyentuh file asli sistem.

---

## 🏗️ Struktur Direktori Proyek

```text
sys-cleaner/
├── Cargo.toml
├── README.md
└── src/
    ├── main.rs         # Entry point, parsing CLI (clap), dan orkestrasi alur
    ├── config.rs       # Daftar target default, whitelist, dan pembaca konfigurasi
    ├── scanner.rs      # Logika walkdir, filter umur file, dan kalkulasi ukuran
    └── cleaner.rs      # Menu interaktif (dialoguer) dan eksekusi penghapusan aman
```

---

## 🛡️ Aturan Keamanan Wajib Selama Pengembangan
1. **Jangan uji coba langsung di direktori sistem utama (`/`, `/usr`, `C:\Windows`)** selama tahap pengembangan. Selalu buat folder dummy khusus pengujian (misalnya `./test_playground/`).
2. **Hindari mengikuti *symbolic link* (`follow_links(false)` pada `walkdir`)** agar aplikasi tidak keluar dari direktori target dan menghapus isi folder asli yang ditautkan.
3. **Selalu tangani `Result` dengan eksplisit**—hindari penggunaan `.unwrap()` pada operasi I/O disk.

## Catatan baru :
- bisa di implementsikan pada 
		- windows
		- Android