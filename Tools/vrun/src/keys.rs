//! `--keys` script parsing (ABI §5, MEMORY-MAP §7).
//!
//! The runner receives the keys as one argument and preloads them into the keyboard queue at
//! boot. The text is a byte string with C-style escapes so a two-character sequence in a shell
//! command line is unambiguous:
//!
//! | Escape | Byte |
//! |---|---|
//! | `\n` | newline (0x0A) |
//! | `\t` | tab (0x09) |
//! | `\r` | carriage return (0x0D) |
//! | `\0` | NUL (0x00) |
//! | `\\` | backslash (0x5C) |
//! | `\xNN` | one byte, `NN` hex |
//!
//! Any other escape is a usage error, as is a trailing lone backslash. Non-ASCII UTF-8 input is
//! accepted and enqueued byte by byte (the keyboard queue is a byte queue).

/// Parses a `--keys` argument into the bytes the keyboard queue receives.
pub fn parse(text: &str) -> Result<Vec<u8>, String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut index = 0;
    while index < bytes.len() {
        let byte = bytes[index];
        if byte != b'\\' {
            out.push(byte);
            index += 1;
            continue;
        }
        index += 1;
        let Some(&escape) = bytes.get(index) else {
            return Err(String::from("`--keys` ends with a lone backslash"));
        };
        index += 1;
        match escape {
            b'n' => out.push(b'\n'),
            b't' => out.push(b'\t'),
            b'r' => out.push(b'\r'),
            b'0' => out.push(0),
            b'\\' => out.push(b'\\'),
            b'x' => {
                let Some(hex) = bytes.get(index..index + 2) else {
                    return Err(String::from(
                        "`--keys` has a truncated `\\x` escape (two hex digits needed)",
                    ));
                };
                let text = std::str::from_utf8(hex)
                    .map_err(|_| String::from("`--keys` has a non-UTF-8 `\\x` escape"))?;
                let value = u8::from_str_radix(text, 16).map_err(|_| {
                    format!("`--keys` has an invalid `\\x{text}` escape (two hex digits needed)")
                })?;
                out.push(value);
                index += 2;
            }
            other => {
                return Err(format!(
                    "`--keys` has an unknown escape `\\{}` (supported: \\n \\t \\r \\0 \\\\ \\xNN)",
                    char::from(other)
                ));
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_text_is_byte_identical() {
        assert_eq!(parse("help ps").expect("plain"), b"help ps");
    }

    #[test]
    fn newline_escape_builds_the_canonical_smoke_script() {
        let keys = parse("help\\nps\\nrun demo\\nexit\\n").expect("escapes");
        assert_eq!(keys, b"help\nps\nrun demo\nexit\n");
    }

    #[test]
    fn every_supported_escape_decodes() {
        assert_eq!(parse("\\n\\t\\r\\0\\\\").expect("escapes"), b"\n\t\r\0\\");
    }

    #[test]
    fn hex_escape_decodes_arbitrary_bytes() {
        assert_eq!(parse("\\x1b[A").expect("escape"), b"\x1b[A");
    }

    #[test]
    fn unknown_escape_is_an_error() {
        let error = parse("\\q").expect_err("unknown escape");
        assert!(error.contains("unknown escape"), "{error}");
    }

    #[test]
    fn trailing_backslash_is_an_error() {
        let error = parse("abc\\").expect_err("lone backslash");
        assert!(error.contains("lone backslash"), "{error}");
    }

    #[test]
    fn truncated_hex_escape_is_an_error() {
        let error = parse("\\x1").expect_err("truncated");
        assert!(error.contains("truncated"), "{error}");
    }

    #[test]
    fn non_ascii_bytes_pass_through() {
        assert_eq!(parse("é").expect("utf8"), "é".as_bytes());
    }
}
