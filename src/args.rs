use clap::{Parser, ValueEnum};

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Radix {
    O,
    D,
    X,
}

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    /// Optional list of files. If omitted, read from stdin.
    pub filenames: Vec<String>,

    /// Locate & print any sequence of at least <number>
    #[arg(short, long = "bytes", default_value_t = 4)]
    pub n: usize,

    /// Print the name of the file before each string
    #[arg(short = 'f', long = "print-file-name")]
    pub f: bool,

    /// Print the location of the string in base 8, 10 or 16
    #[arg(short = 't', long = "radix", value_enum)]
    pub t: Option<Radix>,

    /// An alias for --radix=o
    #[arg(short = 'o', action = clap::ArgAction::SetTrue)]
    pub o: bool,

    /// Include all whitespace as valid string characters
    #[arg(short = 'w', long = "include-all-whitespace")]
    pub w: bool,
}

impl Args {
    pub fn radix(&self) -> Option<Radix> {
        if self.o { Some(Radix::O) } else { self.t }
    }
}
