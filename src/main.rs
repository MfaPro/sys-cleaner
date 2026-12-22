use anyhow::Result;
use clap::Parser;
use dialoguer::{Confirm, MultiSelect};
use indicatif::{ProgressBar, ProgressStyle};
use std::path::Path;
use std::time::Duration;

mod cleaner;
mod scanner;

/// sys-cleaner: CLI untuk membersihkan cache dan file sampah sistem
#[derive(Parser, Debug)]
#[command(name = "sys-cleaner")]
#[command(about = "Pemindai dan pembersih cache sistem yang aman", long_about = None)]
struct Args {
    /// Direktori target untuk dipindai (wajib)
    #[arg(short, long, value_name = "DIR")]
    path: String,

    /// Mode simulasi tanpa menghapus file
    #[arg(long)]
    dry_run: bool,

    /// Filter minimal umur file (hari) sejak terakhir dimodifikasi
    #[arg(long, value_name = "NUM")]
    days: Option<u64>,

    /// Hapus permanen (tanpa trash)
    #[arg(long)]
    permanent: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    let spinner = ProgressBar::new_spinner();
    if let Ok(style) = ProgressStyle::with_template("{spinner:.green} {msg}") {
        spinner.set_style(style);
    }
    spinner.set_message(format!("Memindai {}...", args.path));
    spinner.enable_steady_tick(Duration::from_millis(100));

    let output = scanner::scan(Path::new(&args.path), args.days);

    spinner.finish_and_clear();

    let output = output?;
    scanner::print_summary(&output, args.dry_run);

    if args.dry_run {
        return Ok(());
    }

    if !args.permanent {
        println!("\nMode trash belum tersedia (Tahap 4b). Gunakan --permanent atau --dry-run.");
        return Ok(());
    }

    if output.results.is_empty() {
        println!("\nTidak ada item untuk dihapus.");
        return Ok(());
    }

    // Buat daftar item untuk MultiSelect
    let items: Vec<String> = output
        .results
        .iter()
        .map(|r| {
            format!(
                "{} ({})",
                r.path.display(),
                scanner::format_size(r.size)
            )
        })
        .collect();

    println!("\nPilih item yang ingin dihapus (spasi untuk pilih, enter untuk lanjut):");

    let selections = MultiSelect::new()
        .items(&items)
        .interact()?;

    if selections.is_empty() {
        println!("Tidak ada item yang dipilih.");
        return Ok(());
    }

    // Ambil item yang dipilih
    let selected_items: Vec<scanner::ScanResult> = selections
        .iter()
        .map(|&i| output.results[i].clone())
        .collect();

    // Konfirmasi pertama: hapus N item
    let confirm1 = Confirm::new()
        .with_prompt(format!("Hapus {} item? (ini akan menghapus data)", selected_items.len()))
        .interact()?;

    if !confirm1 {
        println!("Penghapusan dibatalkan.");
        return Ok(());
    }

    // Konfirmasi kedua: hapus permanen tanpa trash
    let confirm2 = Confirm::new()
        .with_prompt("Konfirmasi: hapus permanen (tanpa trash)?")
        .interact()?;

    if !confirm2 {
        println!("Penghapusan dibatalkan.");
        return Ok(());
    }

    println!("\nMenghapus {} item...", selected_items.len());

    let report = cleaner::execute(&selected_items, Path::new(&args.path))?;

    println!("\n=== Laporan Penghapusan ===");
    println!("Berhasil dihapus: {}", report.deleted_count);
    println!("Ruang yang dibebaskan: {}", scanner::format_size(report.freed_space));

    if !report.failed_items.is_empty() {
        println!("\nGagal dihapus ({} item):", report.failed_items.len());
        for (path, reason) in &report.failed_items {
            println!("  - {}: {}", path.display(), reason);
        }
    }

    Ok(())
}
