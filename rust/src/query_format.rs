use std::sync::LazyLock;

use regex::Regex;
use superdb_compiler::ast;
use superdb_compiler::parser::parse_text;

use crate::builtins::{Kind as Builtin, of_kind};
use crate::format::Options;
use crate::tokens::{Kind, Token, tokenize};

/// Returns `None` if `text` has a syntax error, or if formatting would change
/// what it means.
pub fn format(text: &str, options: &Options) -> Option<String> {
    let before = parse(text)?;
    let out = options.finish(layout(text, options));
    (parse(&out)? == before).then_some(out)
}

/// Returns the syntax tree of `text` without source locations.
fn parse(text: &str) -> Option<String> {
    static LOCATION: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r",?loc:\{first:-?\d+,last:-?\d+\}").unwrap());
    let ast = parse_text(text).ok()?;
    let tree = ast::marshal(ast.parsed()).to_string();
    Some(LOCATION.replace_all(&tree, "").into_owned())
}

/// Operators that get a space on each side. Arithmetic isn't here, since `-`
/// is also in flags, timestamps and negative numbers.
const BINARY: [&str; 12] = [
    ":=", "==", "!=", "<=", ">=", "<>", "<", ">", "!~", "~", "=", "||",
];

struct Bracket<'a> {
    open: &'a str,
    is_type: bool,
}

fn layout(text: &str, options: &Options) -> String {
    let unit = if options.insert_spaces {
        " ".repeat(options.tab_size)
    } else {
        "\t".into()
    };
    let tokens = tokenize(text);
    let mut out = String::new();
    let mut brackets: Vec<Bracket> = Vec::new();
    let mut prev: Option<Token> = None;
    let mut line_start = true;
    let mut after_pipe = false;
    let mut space = false;

    for (i, &token) in tokens.iter().enumerate() {
        match token.kind {
            Kind::Space => {
                space = true;
                continue;
            }
            Kind::Newline => {
                if !after_pipe {
                    out.push('\n');
                    line_start = true;
                }
                continue;
            }
            _ => {}
        }
        let innermost = brackets.last();
        let in_type = innermost.is_some_and(|b| b.is_type);
        let opens_type = token.text == "<" && !prev.is_some_and(|t| t.is_operand());
        let closes_type = token.text == ">" && innermost.is_some_and(|b| b.open == "<");
        let is_pipe =
            token.kind == Kind::Pipe && !in_type && !is_type(next_significant(&tokens[i + 1..]));
        let is_key = token.text == ":"
            && prev.is_some_and(|t| matches!(t.kind, Kind::Word | Kind::String))
            && innermost.is_none_or(|b| b.open != "[");
        let is_binary = !opens_type && !closes_type && BINARY.contains(&token.text);

        if closes_type || matches!(token.text, ")" | "]" | "}") {
            brackets.pop();
        }
        if is_pipe && !line_start {
            out.push('\n');
            line_start = true;
        }
        let tight = matches!(token.text, "," | ";" | ")" | "]")
            || prev.is_some_and(|t| matches!(t.text, "(" | "["));
        if line_start {
            out.push_str(&unit.repeat(brackets.len()));
        } else if (space || is_binary) && !tight {
            out.push(' ');
        }
        out.push_str(token.text);

        if opens_type || matches!(token.text, "(" | "[" | "{") {
            brackets.push(Bracket {
                open: token.text,
                is_type: in_type || opens_type || prev.is_some_and(|t| t.text == "::"),
            });
        }
        prev = Some(token);
        line_start = false;
        after_pipe = is_pipe;
        space = is_pipe || is_key || is_binary || token.text == ",";
    }
    out
}

fn next_significant<'a>(tokens: &[Token<'a>]) -> Option<Token<'a>> {
    tokens
        .iter()
        .find(|t| !matches!(t.kind, Kind::Space | Kind::Newline))
        .copied()
}

fn is_type(token: Option<Token>) -> bool {
    token.is_some_and(|t| of_kind(Builtin::Type).any(|b| b.name == t.text))
}
