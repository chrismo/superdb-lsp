use crate::builtins::{Kind, lookup};
use crate::text::is_word;

pub fn hover(text: &str, offset: usize) -> Option<String> {
    let (before, after) = text.split_at(offset);
    let start = before.trim_end_matches(is_word).len();
    let end = text.len() - after.trim_start_matches(is_word).len();
    let b = lookup(&text[start..end])?;
    let kind = match b.kind {
        Kind::Keyword => "keyword",
        Kind::Operator => "operator",
        Kind::Type => "type",
        Kind::Function | Kind::Aggregate => {
            return Some(format!("```spq\n{}\n```\n\n{}", b.signature, b.doc));
        }
    };
    Some(format!("**{}** ({kind})\n\n{}", b.name, b.brief))
}
