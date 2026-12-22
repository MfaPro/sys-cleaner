use clap::Parser;
use anyhow::Result;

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
    days: Option<u32>,
}

fn main() -> Result<()> {
    let args = Args::parse();

    println!("sys-cleaner v0.1.0");
    println!("Target path: {}", args.path);
    println!("Dry-run mode: {}", args.dry_run);

    if let Some(days) = args.days {
        println!("Filter: file lebih tua dari {} hari", days);
    }

    println!("\n[Tahap 1: CLI dasar siap. Scanner belum diimplementasikan.]");

    Ok(())
}
