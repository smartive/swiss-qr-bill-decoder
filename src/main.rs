//! Command line tool to read Swiss QR bills from PDF, PNG or JPEG files and print their data as JSON.

mod args;

use clap::Parser;
use std::io::Write;
use std::process::ExitCode;
use swiss_qr_bill_decoder::get_qr_bill_data;

fn main() -> ExitCode {
    let args = args::Args::parse();

    let results = match get_qr_bill_data(&args.input) {
        Ok(results) => results,
        Err(err) => {
            eprintln!("Error: {}", error_chain(&err));
            return ExitCode::FAILURE;
        }
    };

    let mut qr_codes = Vec::new();
    let mut errors = Vec::new();
    for result in results {
        match result {
            Ok(qr_code) => qr_codes.push(qr_code),
            Err(err) => errors.push(err),
        }
    }

    if args.fail_on_error && !errors.is_empty() {
        eprintln!("Error parsing QR codes");
        for err in &errors {
            eprintln!("{err}");
        }
        return ExitCode::FAILURE;
    }

    let mut stdout = std::io::stdout().lock();
    let written = if args.pretty {
        serde_json::to_writer_pretty(&mut stdout, &qr_codes)
    } else {
        serde_json::to_writer(&mut stdout, &qr_codes)
    };

    match written
        .map_err(std::io::Error::from)
        .and_then(|()| stdout.flush())
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("Error writing JSON: {err}");
            ExitCode::FAILURE
        }
    }
}

/// Format an error with its causes, skipping causes already contained in the previous message
fn error_chain(err: &dyn std::error::Error) -> String {
    let mut message = err.to_string();
    let mut previous = message.clone();
    let mut source = err.source();
    while let Some(cause) = source {
        let text = cause.to_string();
        if !previous.contains(&text) {
            message = format!("{message}: {text}");
        }
        previous = text;
        source = cause.source();
    }
    message
}
