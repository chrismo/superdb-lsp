use std::sync::LazyLock;

use regex::Regex;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::text::{Diagnostic, Range, position};
use crate::tokens::{Kind, tokenize};

const ERROR: u8 = 1;
const WARNING: u8 = 2;

struct Migration {
    code: &'static str,
    pattern: Regex,
    /// The replacement, as [`Regex::replace`] takes it.
    fix: Option<&'static str>,
    severity: u8,
    message: &'static str,
}

type Row = (
    &'static str,
    &'static str,
    Option<&'static str>,
    u8,
    &'static str,
);

const ROWS: [Row; 31] = [
    (
        "deprecated-yield",
        r"\byield\b",
        Some("values"),
        WARNING,
        "'yield' is deprecated, use 'values'",
    ),
    (
        "deprecated-func",
        r"\bfunc\b",
        Some("fn"),
        WARNING,
        "'func' is deprecated, use 'fn'",
    ),
    (
        "deprecated-arrow",
        r"[ \t]*=>[ \t]*",
        Some(" into "),
        WARNING,
        "'=>' is deprecated, use 'into'",
    ),
    (
        "deprecated-parse-zson",
        r"\bparse_zson\s*\(",
        Some("parse_sup("),
        WARNING,
        "'parse_zson' is deprecated, use 'parse_sup'",
    ),
    (
        "implicit-this-grep",
        r"\bgrep\s*\(\s*/([^/'\\]*)/\s*\)",
        Some("grep('$1', this)"),
        WARNING,
        "grep() requires explicit 'this' argument",
    ),
    (
        "implicit-this-grep",
        r"\bgrep\s*\(\s*/([^/'\\]*\\[^/']*)/\s*\)",
        Some("grep(r'$1', this)"),
        WARNING,
        "grep() requires explicit 'this' argument",
    ),
    (
        "implicit-this-grep",
        r#"\bgrep\s*\(\s*('[^']*'|"[^"]*")\s*\)"#,
        Some("grep($1, this)"),
        WARNING,
        "grep() requires explicit 'this' argument",
    ),
    (
        "implicit-this-is",
        r"\bis\s*\(\s*(<[^>]+>)\s*\)",
        Some("is(this, $1)"),
        WARNING,
        "is() requires explicit 'this' argument",
    ),
    (
        "implicit-this-nest-dotted",
        r"\bnest_dotted\s*\(\s*\)",
        Some("nest_dotted(this)"),
        WARNING,
        "nest_dotted() requires explicit 'this' argument",
    ),
    (
        "deprecated-cast-time",
        r#"\btime\s*\(\s*('[^']*'|"[^"]*")\s*\)"#,
        Some("$1::timestamp"),
        WARNING,
        "Function-style cast deprecated, use '::timestamp'",
    ),
    (
        "deprecated-cast-duration",
        r#"\bduration\s*\(\s*('[^']*'|"[^"]*")\s*\)"#,
        Some("$1::duration"),
        WARNING,
        "Function-style cast deprecated, use '::duration'",
    ),
    (
        "deprecated-cast-ip",
        r#"\bip\s*\(\s*('[^']*'|"[^"]*")\s*\)"#,
        Some("$1::ip"),
        WARNING,
        "Function-style cast deprecated, use '::ip'",
    ),
    (
        "deprecated-cast-net",
        r#"\bnet\s*\(\s*('[^']*'|"[^"]*")\s*\)"#,
        Some("$1::net"),
        WARNING,
        "Function-style cast deprecated, use '::net'",
    ),
    (
        "removed-crop",
        r"\bcrop\s*\(",
        None,
        ERROR,
        "'crop()' was removed, use explicit casting",
    ),
    (
        "removed-fill",
        r"\bfill\s*\(",
        None,
        ERROR,
        "'fill()' was removed, use explicit casting",
    ),
    (
        "removed-fit",
        r"\bfit\s*\(",
        None,
        ERROR,
        "'fit()' was removed, use explicit casting",
    ),
    (
        "removed-order",
        r"\border\s*\(",
        None,
        ERROR,
        "'order()' was removed, use explicit casting",
    ),
    (
        "removed-shape",
        r"\bshape\s*\(",
        None,
        ERROR,
        "'shape()' was removed, use explicit casting",
    ),
    (
        "deprecated-has",
        r#"\bhas\s*\(\s*([^,()'"]+?)\s*\)"#,
        Some("is_ok($1)"),
        WARNING,
        "'has(x)' was replaced by 'is_ok(x)' in SuperDB v0.4.0; since v0.5.0 has() takes a record and a field name",
    ),
    (
        "deprecated-quiet",
        r"\bquiet\s*\(",
        Some("ok("),
        WARNING,
        "'quiet()' was removed in SuperDB v0.4.0, use 'ok()'",
    ),
    (
        "deprecated-missing",
        r"\bmissing\s*\(",
        Some("not is_ok("),
        WARNING,
        "'missing(x)' was removed in SuperDB v0.4.0, use 'not is_ok(x)'",
    ),
    (
        "deprecated-fields",
        r"\bfields\s*\(",
        Some("paths("),
        WARNING,
        "'fields()' was replaced by 'paths()' in SuperDB v0.4.0 (use 'keys()' for top-level field names)",
    ),
    (
        "deprecated-unblend",
        r"\bunblend\s*\(",
        Some("defuse("),
        WARNING,
        "'unblend()' was renamed 'defuse()' in SuperDB v0.4.0",
    ),
    (
        "deprecated-max-two-arg",
        r"\bmax\s*\((\s*[^,()]+,)",
        Some("greatest($1"),
        WARNING,
        "Two-argument 'max(a, b)' was renamed 'greatest(a, b)' in SuperDB v0.4.0",
    ),
    (
        "deprecated-min-two-arg",
        r"\bmin\s*\((\s*[^,()]+,)",
        Some("least($1"),
        WARNING,
        "Two-argument 'min(a, b)' was renamed 'least(a, b)' in SuperDB v0.4.0",
    ),
    (
        "deprecated-time-type",
        r"::\s*time\b",
        Some("::timestamp"),
        WARNING,
        "'time' was renamed 'timestamp' in SuperDB v0.4.0; 'time' is now the unimplemented SQL time-of-day type",
    ),
    (
        "deprecated-time-type",
        r"<time>",
        Some("<timestamp>"),
        WARNING,
        "'time' was renamed 'timestamp' in SuperDB v0.4.0; 'time' is now the unimplemented SQL time-of-day type",
    ),
    (
        "removed-unnest-record",
        r"\bunnest\s*\{\s*(\w+)\s*,\s*(\w+)\s*\}",
        Some("unnest $2 with $1"),
        ERROR,
        "'unnest {x, arr}' was removed in SuperDB v0.5.0, use 'unnest arr with x'",
    ),
    (
        "removed-ksuid",
        r"\bksuid\s*\(",
        None,
        ERROR,
        "'ksuid()' was removed in SuperDB v0.4.0; 'uuid()' generates a UUIDv7",
    ),
    (
        "deprecated-fusion-type-func",
        r"\bfusion_type\s*\(",
        Some("super_type("),
        WARNING,
        "'fusion_type()' was renamed 'super_type()' in SuperDB v0.6.0",
    ),
    (
        "deprecated-fusion-type",
        r"\bfusion\s*\(",
        Some("super("),
        WARNING,
        "The type 'fusion(T)' was renamed 'super(T)' in SuperDB v0.6.0",
    ),
];

static MIGRATIONS: LazyLock<Vec<Migration>> = LazyLock::new(|| {
    ROWS.iter()
        .map(|&(code, pattern, fix, severity, message)| Migration {
            code,
            pattern: Regex::new(pattern).unwrap(),
            fix,
            severity,
            message,
        })
        .collect()
});

pub struct Found {
    pub diagnostic: Diagnostic,
    fix: Option<String>,
}

/// Finds deprecated syntax outside of strings and comments, in order.
pub fn find(text: &str) -> Vec<Found> {
    let tokens = tokenize(text);
    let is_code = |offset: usize| {
        let i = tokens.partition_point(|t| t.start <= offset) - 1;
        !matches!(
            tokens[i].kind,
            Kind::String | Kind::Regexp | Kind::Comment | Kind::SlashComment
        )
    };
    let found = |start, end, code, severity, message: &str, fix| Found {
        diagnostic: Diagnostic {
            range: Range {
                start: position(text, start),
                end: position(text, end),
            },
            severity,
            code: Some(code),
            source: "superdb-lsp",
            message: message.to_string(),
        },
        fix,
    };
    let mut all: Vec<(usize, Found)> = Vec::new();
    for m in MIGRATIONS.iter() {
        for c in m.pattern.captures_iter(text) {
            let range = c.get_match().range();
            if !is_code(range.start) {
                continue;
            }
            let fix = m.fix.map(|fix| {
                let mut out = String::new();
                c.expand(fix, &mut out);
                out
            });
            let found = found(range.start, range.end, m.code, m.severity, m.message, fix);
            all.push((range.start, found));
        }
    }
    for t in tokens.iter().filter(|t| t.kind == Kind::SlashComment) {
        let found = found(
            t.start,
            t.start + 2,
            "deprecated-comment-slash",
            WARNING,
            "'//' comments are deprecated, use '--'",
            Some("--".to_string()),
        );
        all.push((t.start, found));
    }
    all.sort_by_key(|(start, _)| *start);
    all.into_iter().map(|(_, found)| found).collect()
}

/// A diagnostic that the client wants fixes for.
#[derive(Deserialize)]
pub struct Requested {
    range: Range,
    code: Option<Value>,
}

pub fn actions(uri: &str, text: &str, requested: &[Requested]) -> Vec<Value> {
    let found = find(text);
    let fixable: Vec<(&Diagnostic, &String)> = found
        .iter()
        .filter_map(|f| Some((&f.diagnostic, f.fix.as_ref()?)))
        .collect();
    let edit = |edits: Vec<Value>| json!({"changes": {uri: edits}});
    let text_edit = |d: &Diagnostic, fix: &str| json!({"range": d.range, "newText": fix});

    let mut actions: Vec<Value> = requested
        .iter()
        .filter_map(|r| {
            let code = r.code.as_ref()?.as_str();
            fixable
                .iter()
                .find(|(d, _)| d.code == code && d.range == r.range)
        })
        .map(|(d, fix)| {
            json!({
                "title": format!("Replace with '{}'", fix.trim()),
                "kind": "quickfix",
                "diagnostics": [d],
                "isPreferred": true,
                "edit": edit(vec![text_edit(d, fix)]),
            })
        })
        .collect();

    if fixable.len() > 1 {
        // LSP forbids overlapping edits. The next request fixes what's left.
        let mut diagnostics: Vec<&Diagnostic> = Vec::new();
        let mut edits = Vec::new();
        for (d, fix) in fixable {
            let overlaps = diagnostics.last().is_some_and(|last| {
                let (start, end) = (d.range.start, last.range.end);
                (start.line, start.character) < (end.line, end.character)
            });
            if !overlaps {
                diagnostics.push(d);
                edits.push(text_edit(d, fix));
            }
        }
        actions.push(json!({
            "title": "Fix all deprecated syntax",
            "kind": "source.fixAll",
            "diagnostics": diagnostics,
            "edit": edit(edits),
        }));
    }
    actions
}
