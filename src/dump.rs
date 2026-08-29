use std::collections::HashMap;
use std::io::{self, Read};

pub const NAMED_BYTES: &[(u8, &str)] = &[
    (0x00, "nul"),
    (0x07, "bel"),
    (0x08, "bs"),
    (0x09, "tab"),
    (0x0a, "lf"),
    (0x0d, "cr"),
    (0x1b, "esc"),
    (0x20, "sp"),
    (0x7f, "del"),
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Row {
    pub offset: u64,
    pub bytes: Vec<u8>,
}

pub fn name_index() -> HashMap<u8, &'static str> {
    NAMED_BYTES.iter().copied().collect()
}

pub fn read_rows<R: Read>(
    mut reader: R,
    width: usize,
    skip: u64,
    length: Option<u64>,
) -> io::Result<Vec<Row>> {
    let mut scratch = vec![0u8; width.max(1)];
    if skip > 0 {
        skip_bytes(&mut reader, skip, &mut scratch)?;
    }
    let mut rows = Vec::new();
    let mut offset = skip;
    let mut left = length;
    loop {
        let want = match left {
            Some(0) => break,
            Some(rest) => rest.min(width as u64) as usize,
            None => width,
        };
        let filled = read_upto(&mut reader, &mut scratch[..want])?;
        if filled == 0 {
            break;
        }
        rows.push(Row {
            offset,
            bytes: scratch[..filled].to_vec(),
        });
        offset += filled as u64;
        if let Some(rest) = left.as_mut() {
            *rest -= filled as u64;
        }
        if filled < want {
            break;
        }
    }
    Ok(rows)
}

fn skip_bytes<R: Read>(reader: &mut R, mut count: u64, scratch: &mut [u8]) -> io::Result<()> {
    while count > 0 {
        let want = count.min(scratch.len() as u64) as usize;
        let filled = read_upto(reader, &mut scratch[..want])?;
        if filled == 0 {
            return Ok(());
        }
        count -= filled as u64;
    }
    Ok(())
}

fn read_upto<R: Read>(reader: &mut R, buf: &mut [u8]) -> io::Result<usize> {
    let mut filled = 0;
    while filled < buf.len() {
        match reader.read(&mut buf[filled..]) {
            Ok(0) => break,
            Ok(count) => filled += count,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error),
        }
    }
    Ok(filled)
}
