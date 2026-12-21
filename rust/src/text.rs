//! Positions in a document, in LSP's UTF-16 units.

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Position {
    pub line: usize,
    pub character: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Range {
    pub start: Position,
    pub end: Position,
}

#[derive(Debug, Serialize)]
pub struct Diagnostic {
    pub range: Range,
    pub severity: u8,
    pub source: &'static str,
    pub message: String,
}

impl Diagnostic {
    pub fn error(range: Range, message: String) -> Diagnostic {
        Diagnostic {
            range,
            severity: 1,
            source: "superdb-lsp",
            message,
        }
    }
}

pub fn position(text: &str, offset: usize) -> Position {
    let before = &text[..text.floor_char_boundary(offset)];
    let line_start = before.rfind('\n').map_or(0, |i| i + 1);
    Position {
        line: before.matches('\n').count(),
        character: before[line_start..].encode_utf16().count(),
    }
}

/// The range is never empty, so that editors show it.
pub fn token_range(text: &str, offset: usize) -> Range {
    let offset = text.floor_char_boundary(offset);
    let rest = &text[offset..];
    let len = rest.find(char::is_whitespace).unwrap_or(rest.len());
    let start = position(text, offset);
    let mut end = position(text, offset + len);
    if end == start {
        end.character += 1;
    }
    Range { start, end }
}

/// `line` is 1-based.
pub fn line_offset(text: &str, line: usize) -> usize {
    text.split_inclusive('\n')
        .take(line.saturating_sub(1))
        .map(str::len)
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn position_counts_utf16_units() {
        let at = |line, character| Position { line, character };
        assert_eq!(position("a\n😀b", 6), at(1, 2));
        assert_eq!(position("é", 1), at(0, 0));
        assert_eq!(position("a\n", 99), at(1, 0));
    }

    #[test]
    fn line_offset_stops_at_the_end() {
        assert_eq!(line_offset("ab\ncd", 1), 0);
        assert_eq!(line_offset("ab\ncd", 2), 3);
        assert_eq!(line_offset("ab\ncd", 9), 5);
    }
}
