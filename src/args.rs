use clap::Parser;
use std::path::PathBuf;

/// Read the QR codes of Swiss QR bills from a PDF, PNG or JPEG file and print their data as JSON
#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Args {
    /// The file to read (pdf, png, jpg or jpeg)
    #[arg(index = 1)]
    pub(crate) input: PathBuf,

    /// Pretty print the JSON output (default: false)
    #[arg(short, long, default_value_t = false)]
    pub(crate) pretty: bool,

    /// If true, the program will exit with an error code if any QR code could not be read (default: false)
    #[arg(short, long, default_value_t = false)]
    pub(crate) fail_on_error: bool,
}
