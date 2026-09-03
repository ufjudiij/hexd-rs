#[path = "../src/cli.rs"]
mod cli;
#[path = "../src/dump.rs"]
mod dump;
#[path = "../src/format.rs"]
mod format;

use std::io::Cursor;

use cli::{parse, ParseError};
use dump::{name_index, read_rows};
use format::{annotate_row, format_row};

fn args(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

#[test]
fn parses_defaults() {
    let options = parse(args(&["file.bin"])).expect("parse");
    assert_eq!(options.width, 16);
    assert_eq!(options.skip, 0);
    assert_eq!(options.length, None);
    assert!(options.gutter);
    assert!(!options.annotate);
    assert_eq!(options.path.to_str(), Some("file.bin"));
}

#[test]
fn parses_equals_form() {
    let options = parse(args(&["--width=8", "--skip=0x10", "file.bin"])).expect("parse");
    assert_eq!(options.width, 8);
    assert_eq!(options.skip, 16);
}

#[test]
fn rejects_bad_width() {
    assert_eq!(
        parse(args(&["--width", "0", "f"])),
        Err(ParseError::WidthOutOfRange(0))
    );
    assert_eq!(
        parse(args(&["--width", "99", "f"])),
        Err(ParseError::WidthOutOfRange(99))
    );
}

#[test]
fn rejects_unknown_flag() {
    assert_eq!(
        parse(args(&["--bogus", "f"])),
        Err(ParseError::UnknownFlag("--bogus".to_string()))
    );
}

#[test]
fn help_stops_parsing() {
    assert_eq!(parse(args(&["--help"])), Err(ParseError::Help));
}

#[test]
fn needs_a_file() {
    assert_eq!(parse(args(&["--width", "4"])), Err(ParseError::MissingFile));
}

#[test]
fn splits_into_rows() {
    let rows = read_rows(Cursor::new(b"abcdefghij".to_vec()), 4, 0, None).expect("read");
    assert_eq!(rows.len(), 3);
    assert_eq!(rows[0].offset, 0);
    assert_eq!(rows[0].bytes, b"abcd".to_vec());
    assert_eq!(rows[2].offset, 8);
    assert_eq!(rows[2].bytes, b"ij".to_vec());
}

#[test]
fn skip_moves_the_offset() {
    let rows = read_rows(Cursor::new(b"0123456789".to_vec()), 2, 4, None).expect("read");
    assert_eq!(rows[0].offset, 4);
    assert_eq!(rows[0].bytes, b"45".to_vec());
}

#[test]
fn length_caps_the_read() {
    let rows = read_rows(Cursor::new(b"0123456789".to_vec()), 4, 0, Some(6)).expect("read");
    let flat: Vec<u8> = rows.iter().flat_map(|row| row.bytes.clone()).collect();
    assert_eq!(flat, b"012345".to_vec());
}

#[test]
fn empty_input_gives_no_rows() {
    let rows = read_rows(Cursor::new(Vec::new()), 16, 0, None).expect("read");
    assert!(rows.is_empty());
}

#[test]
fn row_line_matches_expected() {
    let row = dump::Row {
        offset: 0,
        bytes: b"ab\x00\x7f".to_vec(),
    };
    assert_eq!(format_row(&row, 4, true), "00000000  61 62  00 7f  |ab..|");
}

#[test]
fn gutter_can_be_dropped() {
    let row = dump::Row {
        offset: 0x10,
        bytes: b"ab".to_vec(),
    };
    assert_eq!(format_row(&row, 4, false), "00000010  61 62");
}

#[test]
fn short_rows_keep_the_same_width() {
    let full = dump::Row {
        offset: 0,
        bytes: (0..16u8).collect(),
    };
    let short = dump::Row {
        offset: 0,
        bytes: b"ab".to_vec(),
    };
    assert_eq!(format_row(&full, 16, true).len(), format_row(&short, 16, true).len());
}

#[test]
fn annotations_name_known_bytes() {
    let names = name_index();
    let row = dump::Row {
        offset: 0x20,
        bytes: b"a\nb".to_vec(),
    };
    assert_eq!(annotate_row(&row, &names), Some("00000020  01=lf".to_string()));
    let plain = dump::Row {
        offset: 0,
        bytes: b"abc".to_vec(),
    };
    assert_eq!(annotate_row(&plain, &names), None);
}
