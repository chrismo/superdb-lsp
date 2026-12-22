//! Positions in a document, in LSP's UTF-16 units.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct Position {
    pub line: usize,
    pub character: usize,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Serialize)]
pub struct Range {
    pub start: Position,
    pub end: Position,
}

#[derive(Clone, Debug, Serialize)]
pub struct Diagnostic {
    pub range: Range,
    pub severity: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<&'static str>,
    pub source: &'static str,
    pub message: String,
}

impl Diagnostic {
    pub fn error(range: Range, message: String) -> Diagnostic {
        Diagnostic {
            range,
            severity: 1,
            code: None,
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

/// The inverse of [`position`]. A character past the end of its line means the
/// line's end, as LSP specifies.
pub fn offset(text: &str, position: Position) -> Option<usize> {
    let line = text.split('\n').nth(position.line)?;
    let mut units = 0;
    let column = line.char_indices().find_map(|(i, c)| {
        let found = units >= position.character;
        units += c.len_utf16();
        found.then_some(i)
    });
    Some(line_offset(text, position.line + 1) + column.unwrap_or(line.len()))
}

pub fn is_word(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

pub fn line_before(text: &str, offset: usize) -> &str {
    let before = &text[..offset];
    &before[before.rfind('\n').map_or(0, |i| i + 1)..]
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
    fn offset_inverts_position() {
        let text = "a\n😀b\n";
        for i in [0, 1, 2, 6, 7, 8] {
            assert_eq!(offset(text, position(text, i)), Some(i));
        }
        let at = |line, character| Position { line, character };
        assert_eq!(offset(text, at(0, 99)), Some(1));
        assert_eq!(offset(text, at(9, 0)), None);
    }

    #[test]
    fn line_offset_stops_at_the_end() {
        assert_eq!(line_offset("ab\ncd", 1), 0);
        assert_eq!(line_offset("ab\ncd", 2), 3);
        assert_eq!(line_offset("ab\ncd", 9), 5);
    }
}
