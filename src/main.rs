use std::io;
use std::process::ExitCode;

use clap::Parser;
use rs_exif2json::MAX_INPUT_BYTES_DEFAULT;
use rs_exif2json::stdin2exif2json2stdout;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// Maximum input bytes to read from stdin
    #[arg(long, default_value_t = MAX_INPUT_BYTES_DEFAULT)]
    max_bytes: u64,
}

fn sub(max_bytes: u64) -> Result<(), io::Error> {
    stdin2exif2json2stdout(max_bytes)
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    sub(cli.max_bytes).map(|_| ExitCode::SUCCESS).unwrap_or_else(|e| {
        eprintln!("{e}");
        ExitCode::FAILURE
    })
}
