# hexd-rs

A hex dump viewer with offsets and an ascii gutter. It reads the file in
chunks, so `--skip` and `--length` stay cheap on large inputs.

```
cargo run -- file.bin --width 16
```

Sample line:

```
00000000  7f 45 4c 46 02 01 01 00  00 00 00 00 00 00 00 00  |.ELF............|
```

Flags: `--width`, `--skip`, `--length`, `--annotate`, `--no-gutter`.
Bad flags exit 2, io failures exit 1.

Source: https://github.com/ufjudiij/hexd-rs
