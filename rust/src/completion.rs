use serde::Serialize;

use crate::builtins::{Builtin, Kind, of_kind};
use crate::text::{is_word, line_before};

const FUNCTION: u8 = 3;
const CLASS: u8 = 7;
const KEYWORD: u8 = 14;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Item {
    label: &'static str,
    kind: u8,
    #[serde(skip_serializing_if = "String::is_empty")]
    detail: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    insert_text: Option<String>,
}

impl Item {
    fn new(b: &'static Builtin) -> Item {
        let (kind, detail) = match b.kind {
            Kind::Keyword => (KEYWORD, b.brief.clone()),
            Kind::Operator => (FUNCTION, format!("operator: {}", b.brief)),
            Kind::Type => (CLASS, format!("type: {}", b.brief)),
            Kind::Function => (FUNCTION, format!("function: {}", b.brief)),
            Kind::Aggregate => (FUNCTION, format!("aggregate: {}", b.brief)),
        };
        let is_call = matches!(b.kind, Kind::Function | Kind::Aggregate);
        Item {
            label: &b.name,
            kind,
            detail,
            insert_text: is_call.then(|| format!("{}($1)", b.name)),
        }
    }
}

pub fn complete(text: &str, offset: usize) -> Vec<Item> {
    let line = line_before(text, offset).to_ascii_lowercase();
    let prefix = &line[line.trim_end_matches(is_word).len()..];
    kinds(&line)
        .iter()
        .flat_map(|&kind| of_kind(kind))
        .filter(|b| b.name.starts_with(prefix))
        .map(Item::new)
        .collect()
}

fn kinds(line: &str) -> &'static [Kind] {
    use Kind::*;
    if line.contains("cast(") || line.contains("::") || line.trim_end().ends_with('<') {
        &[Type]
    } else if line.matches('(').count() > line.matches(')').count() {
        &[Function, Aggregate]
    } else {
        &[Keyword, Operator, Function, Aggregate, Type]
    }
}
