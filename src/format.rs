use std::collections::HashMap;
use std::fmt::Write as _;

use crate::dump::Row;

pub fn format_row(row: &Row, width: usize, gutter: bool) -> String {
    let mut hex = String::with_capacity(width * 3 + 2);
    for i in 0..width {
        if i > 0 {
            hex.push(' ');
            if width > 1 && i == width / 2 {
                hex.push(' ');
            }
        }
        match row.bytes.get(i) {
            Some(byte) => {
                let _ = write!(hex, "{byte:02x}");
            }
            None => hex.push_str("  "),
        }
    }
    let mut line = format!("{:08x}  {hex}", row.offset);
    if gutter {
        line.push_str("  |");
        for i in 0..width {
            let ch = match row.bytes.get(i) {
                Some(&byte) if (0x20..0x7f).contains(&byte) => byte as char,
                Some(_) => '.',
                None => ' ',
            };
            line.push(ch);
        }
        line.push('|');
    } else {
        while line.ends_with(' ') {
            line.pop();
        }
    }
    line
}

pub fn annotate_row(row: &Row, names: &HashMap<u8, &'static str>) -> Option<String> {
    let mut parts: Vec<String> = Vec::new();
    for (i, byte) in row.bytes.iter().enumerate() {
        if let Some(name) = names.get(byte) {
            parts.push(format!("{i:02x}={name}"));
        }
    }
    if parts.is_empty() {
        return None;
    }
    Some(format!("{:08x}  {}", row.offset, parts.join(" ")))
}
