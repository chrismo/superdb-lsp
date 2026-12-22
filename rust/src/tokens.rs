#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Newline,
    Space,
    Comment,
    /// A `//` comment, which SuperSQL no longer has.
    SlashComment,
    String,
    Regexp,
    Word,
    Number,
    Pipe,
    Symbol,
}

#[derive(Clone, Copy, Debug)]
pub struct Token<'a> {
    pub kind: Kind,
    pub start: usize,
    pub text: &'a str,
}

const SYMBOLS: [&str; 15] = [
    "...", ":=", "::", "->", "==", "!=", "<>", "<=", ">=", "!~", "=>", "||", "??", "?.", "~",
];

/// Splits `text` into tokens that cover all of it. Never fails, so that it
/// works on text the parser rejects.
pub fn tokenize(text: &str) -> Vec<Token<'_>> {
    let mut tokens: Vec<Token> = Vec::new();
    let mut last: Option<Token> = None;
    let mut start = 0;
    while start < text.len() {
        let (kind, len) = next(&text[start..], last);
        let token = Token {
            kind,
            start,
            text: &text[start..start + len],
        };
        if !matches!(kind, Kind::Space | Kind::Newline) {
            last = Some(token);
        }
        tokens.push(token);
        start += len;
    }
    tokens
}

fn next(rest: &str, last: Option<Token>) -> (Kind, usize) {
    let run = |f: fn(char) -> bool| rest.find(|c| !f(c)).unwrap_or(rest.len());
    let c = rest.chars().next().unwrap();
    if c == '\n' {
        return (Kind::Newline, 1);
    }
    if c.is_whitespace() {
        return (Kind::Space, run(|c| c.is_whitespace() && c != '\n'));
    }
    if rest.starts_with("--") {
        return (Kind::Comment, line_len(rest));
    }
    if rest.starts_with("/*") {
        return (Kind::Comment, rest.find("*/").map_or(rest.len(), |i| i + 2));
    }
    let is_url = last.is_some_and(|t| t.text == ":");
    if rest.starts_with("//") && !is_url {
        return (Kind::SlashComment, line_len(rest));
    }
    if let Some(len) = string_len(rest) {
        return (Kind::String, len);
    }
    if c == '/'
        && !last.is_some_and(|t| t.is_operand())
        && let Some(len) = quoted_len(&rest[1..], '/', true)
        && len > 1
        && !rest[..len].contains('\n')
    {
        return (Kind::Regexp, len + 1);
    }
    if rest.starts_with("|>") {
        return (Kind::Pipe, 2);
    }
    if let Some(s) = SYMBOLS.iter().find(|s| rest.starts_with(**s)) {
        return (Kind::Symbol, s.len());
    }
    if c == '|' {
        return (Kind::Pipe, 1);
    }
    if c.is_ascii_digit() {
        return (Kind::Number, run(|c| c.is_ascii_alphanumeric() || c == '.'));
    }
    if c == '`' {
        return (
            Kind::Word,
            quoted_len(&rest[1..], '`', false).map_or(1, |n| n + 1),
        );
    }
    let is_word = |c: char| c.is_alphanumeric() || c == '_' || c == '$';
    if is_word(c) {
        return (Kind::Word, run(is_word));
    }
    (Kind::Symbol, c.len_utf8())
}

fn line_len(rest: &str) -> usize {
    rest.find('\n').unwrap_or(rest.len())
}

fn string_len(rest: &str) -> Option<usize> {
    let prefix = usize::from(rest.starts_with(['f', 'r']));
    let quote = rest[prefix..].chars().next()?;
    if !matches!(quote, '"' | '\'') {
        return None;
    }
    let body = &rest[prefix + 1..];
    let len = quoted_len(body, quote, !rest.starts_with('r'));
    Some(prefix + 1 + len.unwrap_or_else(|| line_len(body)))
}

/// Returns the length of `body` through its closing `quote`.
fn quoted_len(body: &str, quote: char, escapes: bool) -> Option<usize> {
    let mut chars = body.char_indices();
    while let Some((i, c)) = chars.next() {
        if c == quote {
            return Some(i + 1);
        }
        if escapes && c == '\\' {
            chars.next();
        }
    }
    None
}

impl Token<'_> {
    /// Whether an operator after this token would be binary.
    pub fn is_operand(&self) -> bool {
        use crate::builtins::{Kind as Builtin, lookup};
        match self.kind {
            Kind::String | Kind::Regexp | Kind::Number => true,
            Kind::Word => !lookup(self.text)
                .is_some_and(|b| matches!(b.kind, Builtin::Keyword | Builtin::Operator)),
            Kind::Symbol => matches!(self.text, ")" | "]" | "}"),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(text: &str) -> Vec<(Kind, &str)> {
        let tokens = tokenize(text);
        assert_eq!(tokens.iter().map(|t| t.text).collect::<String>(), text);
        tokens
            .iter()
            .filter(|t| t.kind != Kind::Space)
            .map(|t| (t.kind, t.text))
            .collect()
    }

    #[test]
    fn division_is_not_a_regexp() {
        assert_eq!(kinds("a / b / c")[1], (Kind::Symbol, "/"));
        assert_eq!(kinds("where /a b/")[1], (Kind::Regexp, "/a b/"));
    }

    #[test]
    fn strings() {
        assert_eq!(kinds(r"r'\' x")[0], (Kind::String, r"r'\'"));
        assert_eq!(kinds(r#"f"\"é" x"#)[0], (Kind::String, r#"f"\"é""#));
        assert_eq!(kinds("'open\nx")[0], (Kind::String, "'open"));
        assert_eq!(kinds("`a b`")[0], (Kind::Word, "`a b`"));
    }

    #[test]
    fn urls_are_not_comments() {
        assert_eq!(kinds("https://a")[2], (Kind::Symbol, "/"));
        assert_eq!(kinds("a // b")[1], (Kind::SlashComment, "// b"));
    }
}
