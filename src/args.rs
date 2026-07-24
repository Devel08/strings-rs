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
    #[arg(short, default_value_t = 4)]
    pub n: usize,

    /// Print the name of the file before each string
    #[arg(short = 'f')]
    pub f: bool,

    /// Print the location of the string in base 8, 10 or 16
    #[arg(short, value_enum)]
    pub t: Option<Radix>,
}
