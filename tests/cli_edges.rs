#[path = "../src/cli.rs"]
mod cli;

use cli::{parse, ParseError};

fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

#[test]
fn double_dash_makes_the_next_word_a_path() {
    let options = parse(args(&["--", "--width"])).expect("parse");
    assert_eq!(options.path.to_str(), Some("--width"));
}

#[test]
fn a_flag_without_a_value_is_reported() {
    assert_eq!(
        parse(args(&["--width"])),
        Err(ParseError::MissingValue("--width"))
    );
}

#[test]
fn two_paths_are_rejected() {
    assert_eq!(
        parse(args(&["one.bin", "two.bin"])),
        Err(ParseError::ExtraArgument("two.bin".to_string()))
    );
}

#[test]
fn hex_skip_is_accepted() {
    let options = parse(args(&["--skip", "0x40", "a.bin"])).expect("parse");
    assert_eq!(options.skip, 64);
}

#[test]
fn bad_numbers_name_the_flag() {
    assert_eq!(
        parse(args(&["--length", "ten", "a.bin"])),
        Err(ParseError::BadNumber("--length", "ten".to_string()))
    );
}
