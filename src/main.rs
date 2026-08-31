mod cli;
mod dump;
mod format;

use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::process::ExitCode;

use cli::{Options, ParseError};

const EXIT_IO: u8 = 1;
const EXIT_USAGE: u8 = 2;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match cli::parse(args) {
        Ok(options) => run(&options),
        Err(ParseError::Help) => {
            print!("{}", cli::USAGE);
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("hexd: {}", error.message());
            eprintln!("run --help for usage");
            ExitCode::from(EXIT_USAGE)
        }
    }
}

fn run(options: &Options) -> ExitCode {
    let file = match File::open(&options.path) {
        Ok(file) => file,
        Err(error) => {
            eprintln!("hexd: {}: {}", options.path.display(), error);
            return ExitCode::from(EXIT_IO);
        }
    };
    let rows = match dump::read_rows(file, options.width, options.skip, options.length) {
        Ok(rows) => rows,
        Err(error) => {
            eprintln!("hexd: {}: {}", options.path.display(), error);
            return ExitCode::from(EXIT_IO);
        }
    };
    let names = if options.annotate {
        Some(dump::name_index())
    } else {
        None
    };
    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());
    for row in &rows {
        let line = format::format_row(row, options.width, options.gutter);
        if writeln!(out, "{line}").is_err() {
            return ExitCode::from(EXIT_IO);
        }
        if let Some(names) = names.as_ref() {
            if let Some(note) = format::annotate_row(row, names) {
                if writeln!(out, "{note}").is_err() {
                    return ExitCode::from(EXIT_IO);
                }
            }
        }
    }
    if out.flush().is_err() {
        return ExitCode::from(EXIT_IO);
    }
    ExitCode::SUCCESS
}
