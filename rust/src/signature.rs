use serde_json::{Value, json};

use crate::builtins::{Builtin, lookup};
use crate::text::is_word;

pub fn help(text: &str, offset: usize) -> Option<Value> {
    let (name, argument) = enclosing_call(&text[..offset])?;
    let b = lookup(name).filter(|b| !b.signature.is_empty())?;
    let active = argument.min(b.parameters.len().saturating_sub(1));
    Some(json!({
        "signatures": [{
            "label": b.signature,
            "documentation": {"kind": "plaintext", "value": b.doc},
            "parameters": parameters(b),
        }],
        "activeSignature": 0,
        "activeParameter": active,
    }))
}

fn parameters(b: &Builtin) -> Vec<Value> {
    let signature = &b.signature;
    let mut from = signature.find('(').map_or(0, |i| i + 1);
    let mut parameters = Vec::new();
    for p in &b.parameters {
        let Some(start) = signature[from..].find(&p.name).map(|i| from + i) else {
            continue;
        };
        let name_end = start + p.name.len();
        let end = signature[name_end..]
            .find([',', ')'])
            .map_or(signature.len(), |i| name_end + i);
        parameters.push(json!({
            "label": [start, end],
            "documentation": {"kind": "plaintext", "value": p.doc},
        }));
        from = (end + 1).min(signature.len());
    }
    parameters
}

/// Returns the name of the function whose call is open at the end of `text`,
/// and the index of the argument there.
fn enclosing_call(text: &str) -> Option<(&str, usize)> {
    let mut depth = 0;
    let mut commas = 0;
    for (i, b) in text.bytes().enumerate().rev() {
        match b {
            b')' => depth += 1,
            b'(' if depth == 0 => {
                let before = &text[..i];
                let name = &before[before.trim_end_matches(is_word).len()..];
                return (!name.is_empty()).then_some((name, commas));
            }
            b'(' => depth -= 1,
            b',' if depth == 0 => commas += 1,
            _ => {}
        }
    }
    None
}
