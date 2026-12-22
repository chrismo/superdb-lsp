use superdb_compiler::parser::{Error, parse_text};

use crate::migration;
use crate::text::{Diagnostic, token_range};

pub fn diagnostics(text: &str) -> Vec<Diagnostic> {
    if text.trim().is_empty() {
        return Vec::new();
    }
    let mut diagnostics = match parse_text(text) {
        Ok(_) => Vec::new(),
        Err(Error::Parse(errors)) => errors
            .0
            .into_iter()
            .map(|e| {
                let offset = usize::try_from(e.pos).unwrap_or(0);
                Diagnostic::error(token_range(text, offset), e.msg)
            })
            .collect(),
        Err(Error::Io(e)) => vec![Diagnostic::error(token_range(text, 0), e.to_string())],
    };
    diagnostics.extend(migration::find(text).into_iter().map(|m| m.diagnostic));
    diagnostics
}
