use anyhow::Result;
use clap::Parser;
use dialoguer::{Confirm, MultiSelect};
use indicatif::{ProgressBar, ProgressStyle};
use std::path::Path;
use std::time::Duration;

mod cleaner;
mod config;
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
}

fn main() -> Result<()> {
    let args = Args::parse();

    let spinner = ProgressBar::new_spinner();
    if let Ok(style) = ProgressStyle::with_template("{spinner:.green} {msg}") {
        spinner.set_style(style);
    }
    spinner.set_message(format!("Memindai {}...", args.path));
    spinner.enable_steady_tick(Duration::from_millis(100));

    let root_canonical = match std::fs::canonicalize(Path::new(&args.path)) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("Error: cannot canonicalize path: {}", e);
            return Err(e.into());
        }
    };

    let config = config::Config::load(None)
        .map_err(|e| anyhow::anyhow!(e))?;

    let output = scanner::scan(&root_canonical, args.days, &config);

    spinner.finish_and_clear();

    let output = output?;
    scanner::print_summary(&output, args.dry_run);

    if args.dry_run {
        return Ok(());
    }

    if output.results.is_empty() {
        println!("\nTidak ada item untuk dipindahkan.");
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

    println!("\nPilih item yang ingin dipindahkan ke trash (spasi untuk pilih, enter untuk lanjut):");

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

    // Konfirmasi: pindahkan N item ke trash
    let confirm = Confirm::new()
        .with_prompt(format!("Pindahkan {} item ke trash?", selected_items.len()))
        .interact()?;

    if !confirm {
        println!("Dibatalkan.");
        return Ok(());
    }

    println!("\nMemindahkan {} item ke trash...", selected_items.len());

    let report = cleaner::execute(&selected_items, Path::new(&args.path))?;

    println!("\n=== Laporan Penghapusan ===");
    println!("Berhasil dipindahkan: {}", report.deleted_count);
    println!("Ruang yang dibebaskan: {}", scanner::format_size(report.freed_space));

    if !report.failed_items.is_empty() {
        println!("\nGagal dipindahkan ({} item):", report.failed_items.len());
        for (path, reason) in &report.failed_items {
            println!("  - {}: {}", path.display(), reason);
        }
    }

    Ok(())
}
