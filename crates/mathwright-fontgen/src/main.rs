//! Command-line entry point for the Mathwright oracle generator.

use std::path::PathBuf;

use clap::Parser;
use mathwright_fontgen::{generate_file, to_json};

#[derive(Parser, Debug)]
#[command(
    name = "mathwright-fontgen",
    about = "Generate font metrics oracle JSON"
)]
struct Args {
    /// Path to an OpenType math font.
    #[arg(long)]
    font: PathBuf,
    /// Output JSON path (stdout when omitted).
    #[arg(long)]
    output: Option<PathBuf>,
}

fn main() -> std::process::ExitCode {
    let args = Args::parse();
    let oracle = match generate_file(&args.font) {
        Ok(oracle) => oracle,
        Err(error) => {
            eprintln!("mathwright-fontgen: {error}");
            return std::process::ExitCode::from(2);
        }
    };
    let json = match to_json(&oracle) {
        Ok(json) => json,
        Err(error) => {
            eprintln!("mathwright-fontgen: {error}");
            return std::process::ExitCode::from(2);
        }
    };
    match args.output {
        Some(path) => {
            if let Some(parent) = path.parent()
                && let Err(error) = std::fs::create_dir_all(parent)
            {
                eprintln!("mathwright-fontgen: cannot create directory: {error}");
                return std::process::ExitCode::from(2);
            }
            if let Err(error) = std::fs::write(&path, json) {
                eprintln!("mathwright-fontgen: cannot write output: {error}");
                return std::process::ExitCode::from(2);
            }
        }
        None => print!("{json}"),
    }
    std::process::ExitCode::SUCCESS
}
