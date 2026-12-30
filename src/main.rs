mod args;
mod core;

use args::Args;
use clap::Parser;
use std::fs::File;
use std::io::{self, BufReader};

fn main() {
    let args = Args::parse();
    let encoding = args.encoding.unwrap_or_default();
    let mut has_error = false;

    if args.filenames.is_empty() {
        if let Err(e) = core::strings(
            io::stdin(),
            None,
            args.n,
            args.radix(),
            args.f,
            args.w,
            encoding,
            args.output_separator.as_bytes(),
            io::stdout(),
        ) {
            eprintln!("{}", e);
            has_error = true;
        }
    } else {
        for filename in &args.filenames {
            let file = match File::open(filename) {
                Ok(f) => f,
                Err(e) => {
                    eprintln!("strings: '{}': {}", filename, e);
                    has_error = true;
                    continue;
                }
            };

            let reader = BufReader::new(file);

            if let Err(e) = core::strings(
                reader,
                Some(filename),
                args.n,
                args.radix(),
                args.f,
                args.w,
                encoding,
                args.output_separator.as_bytes(),
                io::stdout(),
            ) {
                eprintln!("{}", e);
                has_error = true;
            }
        }
    }

    if has_error {
        std::process::exit(1);
    }
}
