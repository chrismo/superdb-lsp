use superdb::sup::{Formatter, Reader};
use superdb::{Context, Value};

use crate::format::Options;
use crate::text::{Diagnostic, line_offset, token_range};

pub fn is_data_file(uri: &str) -> bool {
    uri.to_lowercase().ends_with(".sup")
}

fn parse(text: &str) -> superdb::Result<Vec<Value>> {
    Reader::new(&Context::new(), text.as_bytes()).collect()
}

/// Reports only the first error: the reader doesn't say if it can continue.
pub fn diagnostics(text: &str) -> Vec<Diagnostic> {
    let Err(e) = parse(text) else {
        return Vec::new();
    };
    let message = e.to_string();
    let offset = line_offset(text, error_line(&message).unwrap_or(1));
    vec![Diagnostic::error(token_range(text, offset), message)]
}

/// The superdb crate gives an error's line only in its message.
fn error_line(message: &str) -> Option<usize> {
    let (line, _) = message.strip_prefix("line ")?.split_once(':')?;
    line.parse().ok()
}

fn has_comment(text: &str) -> bool {
    let mut in_string = false;
    let mut bytes = text.bytes().peekable();
    while let Some(b) = bytes.next() {
        match b {
            b'\\' if in_string => {
                bytes.next();
            }
            b'"' => in_string = !in_string,
            b'/' if !in_string && matches!(bytes.peek(), Some(b'/' | b'*')) => return true,
            _ => {}
        }
    }
    false
}

/// Returns `None` on any error, or if there are comments, since the parsed
/// values would be missing part of the file.
pub fn format(text: &str, options: &Options) -> Option<String> {
    if has_comment(text) {
        return None;
    }
    let values = parse(text).ok().filter(|v| !v.is_empty())?;
    let indent = if options.insert_spaces {
        options.tab_size
    } else {
        4
    };
    let mut formatter = Formatter::with_pretty(indent);
    let lines: Vec<String> = values.iter().map(|v| formatter.format(v)).collect();
    Some(options.finish(lines.join("\n")))
}
