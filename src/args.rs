use clap::{CommandFactory, FromArgMatches, Parser, ValueEnum};

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Radix {
    O,
    D,
    X,
}

#[derive(ValueEnum, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Encoding {
    #[value(name = "s")]
    #[default]
    SevenBit,
    #[value(name = "S")]
    EightBit,
    #[value(name = "b")]
    U16Big,
    #[value(name = "l")]
    U16Little,
    #[value(name = "B")]
    U32Big,
    #[value(name = "L")]
    U32Little,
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

    /// Select character size and endianness
    #[arg(short = 'e', long = "encoding", value_enum)]
    pub encoding: Option<Encoding>,

    /// String used to separate strings in output
    #[arg(short = 's', long = "output-separator", default_value = "\n")]
    pub output_separator: String,
}

impl Args {
    pub fn parse() -> Self {
        let matches = Self::command()
            .disable_version_flag(true)
            .arg(
                clap::Arg::new("version")
                    .short('V')
                    .visible_short_alias('v')
                    .long("version")
                    .help("Print version")
                    .action(clap::ArgAction::Version),
            )
            .get_matches();
        Self::from_arg_matches(&matches).unwrap_or_else(|e| e.exit())
    }

    pub fn radix(&self) -> Option<Radix> {
        if self.o { Some(Radix::O) } else { self.t }
    }
}
