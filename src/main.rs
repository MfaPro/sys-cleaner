use anyhow::Result;
use clap::Parser;
use indicatif::{ProgressBar, ProgressStyle};
use std::path::Path;
use std::time::Duration;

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

    let output = scanner::scan(Path::new(&args.path), args.days);

    spinner.finish_and_clear();

    let output = output?;
    scanner::print_summary(&output, args.dry_run);

    Ok(())
}
