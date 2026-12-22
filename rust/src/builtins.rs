use std::collections::HashMap;
use std::sync::LazyLock;

use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Keyword,
    Operator,
    Type,
    Function,
    Aggregate,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Builtin {
    pub name: String,
    pub kind: Kind,
    #[serde(default)]
    pub brief: String,
    #[serde(default)]
    pub doc: String,
    #[serde(default)]
    pub signature: String,
    #[serde(default)]
    pub parameters: Vec<Parameter>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Parameter {
    pub name: String,
    pub doc: String,
}

static BUILTINS: LazyLock<Vec<Builtin>> =
    LazyLock::new(|| serde_json::from_str(include_str!("builtins.json")).unwrap());

/// Functions and aggregates come last in builtins.json, so they win over
/// keywords, operators and types of the same name.
static BY_NAME: LazyLock<HashMap<&str, &Builtin>> =
    LazyLock::new(|| BUILTINS.iter().map(|b| (b.name.as_str(), b)).collect());

pub fn of_kind(kind: Kind) -> impl Iterator<Item = &'static Builtin> {
    BUILTINS.iter().filter(move |b| b.kind == kind)
}

pub fn lookup(name: &str) -> Option<&'static Builtin> {
    BY_NAME.get(name.to_ascii_lowercase().as_str()).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn functions_win_over_keywords() {
        assert_eq!(lookup("CAST").unwrap().kind, Kind::Function);
        assert_eq!(lookup("count").unwrap().kind, Kind::Aggregate);
        assert_eq!(lookup("uuid").unwrap().kind, Kind::Function);
    }

    #[test]
    fn signatures_name_their_parameters() {
        for b in BUILTINS.iter() {
            for p in &b.parameters {
                assert!(b.signature.contains(&p.name), "{}: {}", b.name, p.name);
            }
        }
    }
}
