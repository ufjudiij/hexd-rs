use std::path::PathBuf;

pub const DEFAULT_WIDTH: usize = 16;
pub const MAX_WIDTH: usize = 64;

pub const USAGE: &str = "usage: hexd [options] <file>

options:
  --width N     bytes per row, 1..=64 (default 16)
  --skip N      start N bytes into the file
  --length N    stop after N bytes
  --annotate    name well known bytes under each row
  --no-gutter   drop the ascii column
  -h, --help    print this text
";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Options {
    pub path: PathBuf,
    pub width: usize,
    pub skip: u64,
    pub length: Option<u64>,
    pub annotate: bool,
    pub gutter: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    Help,
    MissingFile,
    UnknownFlag(String),
    MissingValue(&'static str),
    BadNumber(&'static str, String),
    WidthOutOfRange(u64),
    ExtraArgument(String),
}

impl ParseError {
    pub fn message(&self) -> String {
        match self {
            ParseError::Help => USAGE.to_string(),
            ParseError::MissingFile => "no input file given".to_string(),
            ParseError::UnknownFlag(flag) => format!("unknown flag: {flag}"),
            ParseError::MissingValue(flag) => format!("{flag} needs a value"),
            ParseError::BadNumber(flag, raw) => format!("{flag} wants a number, got {raw}"),
            ParseError::WidthOutOfRange(width) => {
                format!("width {width} is outside 1..={MAX_WIDTH}")
            }
            ParseError::ExtraArgument(arg) => format!("unexpected argument: {arg}"),
        }
    }
}

pub fn parse<I, S>(args: I) -> Result<Options, ParseError>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    let mut width = DEFAULT_WIDTH;
    let mut skip = 0u64;
    let mut length: Option<u64> = None;
    let mut annotate = false;
    let mut gutter = true;
    let mut path: Option<PathBuf> = None;
    let mut pending: Option<&'static str> = None;
    let mut literal = false;

    for raw in args {
        let arg = raw.into();
        if let Some(flag) = pending.take() {
            match flag {
                "--width" => width = width_value(&arg)?,
                "--skip" => skip = number(flag, &arg)?,
                _ => length = Some(number(flag, &arg)?),
            }
            continue;
        }
        if literal {
            set_path(&mut path, &arg)?;
            continue;
        }
        match arg.as_str() {
            "--" => literal = true,
            "-h" | "--help" => return Err(ParseError::Help),
            "--annotate" => annotate = true,
            "--no-gutter" => gutter = false,
            "--width" => pending = Some("--width"),
            "--skip" => pending = Some("--skip"),
            "--length" => pending = Some("--length"),
            _ if arg.starts_with("--width=") => width = width_value(&arg[8..])?,
            _ if arg.starts_with("--skip=") => skip = number("--skip", &arg[7..])?,
            _ if arg.starts_with("--length=") => length = Some(number("--length", &arg[9..])?),
            _ if arg.len() > 1 && arg.starts_with('-') => {
                return Err(ParseError::UnknownFlag(arg));
            }
            _ => set_path(&mut path, &arg)?,
        }
    }

    if let Some(flag) = pending {
        return Err(ParseError::MissingValue(flag));
    }
    Ok(Options {
        path: path.ok_or(ParseError::MissingFile)?,
        width,
        skip,
        length,
        annotate,
        gutter,
    })
}

fn set_path(slot: &mut Option<PathBuf>, arg: &str) -> Result<(), ParseError> {
    if slot.is_some() {
        return Err(ParseError::ExtraArgument(arg.to_string()));
    }
    *slot = Some(PathBuf::from(arg));
    Ok(())
}

fn width_value(raw: &str) -> Result<usize, ParseError> {
    let value = number("--width", raw)?;
    if value == 0 || value > MAX_WIDTH as u64 {
        return Err(ParseError::WidthOutOfRange(value));
    }
    Ok(value as usize)
}

fn number(flag: &'static str, raw: &str) -> Result<u64, ParseError> {
    let text = raw.trim();
    let (radix, digits) = match text.strip_prefix("0x").or_else(|| text.strip_prefix("0X")) {
        Some(rest) => (16, rest),
        None => (10, text),
    };
    u64::from_str_radix(digits, radix).map_err(|_| ParseError::BadNumber(flag, raw.to_string()))
}
