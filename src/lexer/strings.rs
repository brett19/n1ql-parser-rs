//! Faithful Rust translation of `util.go` string and escape sequence processing.

/// Handle permitted JSON escape sequences along with appropriate quotation mark escaping.
/// Allowing '' as an escaped ' in single-quoted strings, and `` as an escaped ` in back-quoted identifiers.
pub fn process_escape_sequences(s: &str) -> Result<String, String> {
    if s.len() < 2 {
        return Err("invalid string: too short".to_string());
    }
    let bytes = s.as_bytes();
    let quote = bytes[0];
    if bytes[bytes.len() - 1] != quote {
        return Err("missing closing quote".to_string());
    }

    let mut result = Vec::with_capacity(s.len() - 2);
    let mut r = 1;
    while r < bytes.len() - 1 {
        let c = bytes[r];
        r += 1;
        if c == b'\\' {
            if r == bytes.len() - 1 {
                return Err("missing closing quote".to_string());
            }
            let escape_char = bytes[r];
            r += 1;
            match escape_char {
                b'b' => result.push(b'\x08'),
                b'f' => result.push(b'\x0c'),
                b'n' => result.push(b'\n'),
                b'r' => result.push(b'\r'),
                b't' => result.push(b'\t'),
                b'/' => result.push(b'/'),
                b'\\' => result.push(b'\\'),
                b'"' => result.push(b'"'),
                b'\'' => result.push(b'\''),
                b'`' => result.push(b'`'),
                b'u' => {
                    if r + 4 > bytes.len() - 1 {
                        return Err("invalid escape sequence".to_string());
                    }
                    let hex_str = std::str::from_utf8(&bytes[r..r+4])
                        .map_err(|_| "invalid escape sequence".to_string())?;
                    let rn = u16::from_str_radix(hex_str, 16)
                        .map_err(|_| "invalid escape sequence".to_string())?;
                    r += 4;

                    let mut rune = rn as u32;
                    // Check if it's a UTF-16 high surrogate (0xD800..=0xDBFF)
                    if (0xD800..=0xDBFF).contains(&rn) {
                        if r + 6 > bytes.len() - 1 || bytes[r] != b'\\' || bytes[r+1] != b'u' {
                            rune = std::char::REPLACEMENT_CHARACTER as u32;
                        } else {
                            r += 2;
                            let hex_str2 = std::str::from_utf8(&bytes[r..r+4])
                                .map_err(|_| "invalid escape sequence".to_string())?;
                            let rn2 = u16::from_str_radix(hex_str2, 16)
                                .map_err(|_| "invalid escape sequence".to_string())?;
                            r += 4;
                            // Decode surrogate pair
                            if (0xDC00..=0xDFFF).contains(&rn2) {
                                rune = (((rn - 0xD800) as u32) << 10) + (rn2 - 0xDC00) as u32 + 0x10000;
                            } else {
                                rune = std::char::REPLACEMENT_CHARACTER as u32;
                            }
                        }
                    } else if (0xDC00..=0xDFFF).contains(&rn) {
                        // Unpaired low surrogate is invalid, replaced with replacement char
                        rune = std::char::REPLACEMENT_CHARACTER as u32;
                    }

                    if let Some(ch) = std::char::from_u32(rune) {
                        let mut buf = [0; 4];
                        result.extend_from_slice(ch.encode_utf8(&mut buf).as_bytes());
                    } else {
                        let mut buf = [0; 4];
                        result.extend_from_slice(std::char::REPLACEMENT_CHARACTER.encode_utf8(&mut buf).as_bytes());
                    }
                }
                _ => return Err("invalid escape sequence".to_string()),
            }
        } else {
            result.push(c);
            if quote == b'\'' && c == b'\'' {
                if r >= bytes.len() - 1 || bytes[r] != b'\'' {
                    return Err("unescaped embedded quote".to_string());
                }
                r += 1;
            } else if quote == b'`' && c == b'`' {
                if r >= bytes.len() - 1 || bytes[r] != b'`' {
                    return Err("unescaped embedded quote".to_string());
                }
                r += 1;
            } else if quote == c {
                return Err("unescaped embedded quote".to_string());
            }
        }
    }

    String::from_utf8(result).map_err(|_| "invalid UTF-8".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_escape_sequences() {
        assert_eq!(process_escape_sequences("\"hello\"").unwrap(), "hello");
        assert_eq!(process_escape_sequences("\"hello\\nworld\"").unwrap(), "hello\nworld");
        assert_eq!(process_escape_sequences("'hello''world'").unwrap(), "hello'world");
        assert_eq!(process_escape_sequences("`hello``world`").unwrap(), "hello`world");
        assert_eq!(process_escape_sequences("\"\\u0041\"").unwrap(), "A");
        // Surrogate pair: \uD83D\uDE00 is emoji grinning face 😀
        assert_eq!(process_escape_sequences("\"\\uD83D\\uDE00\"").unwrap(), "😀");
    }

    #[test]
    fn test_escape_errors() {
        assert!(process_escape_sequences("\"hello").is_err());
        assert!(process_escape_sequences("\"hello'world\"").is_ok());
        assert!(process_escape_sequences("'hello'world'").is_err()); // unescaped embedded quote
    }
}
