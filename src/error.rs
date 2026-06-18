//! Error types for n1ql-parser.
//!
//! Parity bar (settled): we match *which* inputs error and the error
//! **line/column**; exact message text is best-effort. `position` is the
//! 0-based byte offset; line/column are 1-based to mirror the Go parser's
//! `ErrorContext` output.

use std::fmt;

/// A lexical error produced by the logos layer (an unrecognized byte sequence,
/// or a malformed string/identifier once Phase 1 lands).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexError {
    /// Byte span of the offending input.
    pub span: std::ops::Range<usize>,
    /// Best-effort description; populated by string/escape handling in Phase 1.
    pub message: Option<String>,
}

/// A parse error. Carries enough position information to compare against the Go
/// parser's reported line/column.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub message: String,
    /// 0-based byte offset into the input where the error was detected.
    pub position: usize,
    /// 1-based line, mirroring Go's reporting (`ErrorContext`).
    pub line: usize,
    /// 1-based column.
    pub column: usize,
}

impl ParseError {
    /// Compute 1-based line/column for a byte offset in `input`.
    pub fn from_offset(input: &str, position: usize, message: impl Into<String>) -> Self {
        let mut line = 1usize;
        let mut col = 1usize;
        for (i, ch) in input.char_indices() {
            if i >= position {
                break;
            }
            if ch == '\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
        }
        ParseError {
            message: message.into(),
            position,
            line,
            column: col,
        }
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} - line {}, column {}",
            self.message, self.line, self.column
        )
    }
}

impl std::error::Error for ParseError {}
