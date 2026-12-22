//! Runs conformance/cases.json against a language server over stdio.
//!
//! Tests this crate's binary, or the one named by `LSP_BIN`. Set
//! `LSP_SKIP_GO_DIFFERS=1` to skip the cases where Go is known to differ.

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::{Value, json};

fn run(messages: &[Value]) -> Vec<Value> {
    let bin = std::env::var("LSP_BIN").unwrap_or(env!("CARGO_BIN_EXE_superdb-lsp").into());
    let mut child = Command::new(bin)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut input = Vec::new();
    for m in messages {
        let body = m.to_string();
        write!(input, "Content-Length: {}\r\n\r\n{body}", body.len()).unwrap();
    }
    // A server that exits early closes the pipe; its missing replies fail the case.
    let _ = child.stdin.take().unwrap().write_all(&input);
    let out = child.wait_with_output().unwrap();
    parse_messages(&out.stdout)
}

fn parse_messages(mut out: &[u8]) -> Vec<Value> {
    let mut messages = Vec::new();
    while !out.is_empty() {
        let end = out.windows(4).position(|w| w == b"\r\n\r\n").unwrap();
        let header = std::str::from_utf8(&out[..end]).unwrap();
        let len: usize = header["Content-Length: ".len()..].parse().unwrap();
        let body = &out[end + 4..][..len];
        messages.push(serde_json::from_slice(body).unwrap());
        out = &out[end + 4 + len..];
    }
    messages
}

fn request(id: i64, method: &str, params: Value) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params})
}

fn notification(method: &str, params: Value) -> Value {
    json!({"jsonrpc": "2.0", "method": method, "params": params})
}

/// Whether `got` has everything in `want`; objects may have extra keys.
fn matches(want: &Value, got: &Value) -> bool {
    match (want, got) {
        (Value::Object(w), Value::Object(g)) => w
            .iter()
            .all(|(k, v)| matches(v, g.get(k).unwrap_or(&Value::Null))),
        (Value::Array(w), Value::Array(g)) => {
            w.len() == g.len() && w.iter().zip(g).all(|(w, g)| matches(w, g))
        }
        // Go sends null for an empty list.
        (Value::Array(w), Value::Null) => w.is_empty(),
        _ => want == got,
    }
}

/// The byte offset of an LSP position.
fn offset(text: &str, position: &Value) -> usize {
    let line = position["line"].as_u64().unwrap() as usize;
    let units = position["character"].as_u64().unwrap() as usize;
    let start: usize = text.split_inclusive('\n').take(line).map(str::len).sum();
    let before: Vec<u16> = text[start..].encode_utf16().take(units).collect();
    start + String::from_utf16(&before).unwrap().len()
}

fn apply(text: &str, edits: &Value) -> Result<String, String> {
    let mut edits: Vec<_> = edits
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            let at = |end: &str| offset(text, &e["range"][end]);
            (at("start"), at("end"), e["newText"].as_str().unwrap())
        })
        .collect();
    edits.sort();
    if edits.windows(2).any(|w| w[0].1 > w[1].0) {
        return Err(format!("overlapping edits: {edits:?}"));
    }
    let mut out = text.to_string();
    for (start, end, new) in edits.into_iter().rev() {
        out.replace_range(start..end, new);
    }
    Ok(out)
}

/// Checks the codes of the migration diagnostics, then the text after fixing
/// them all.
fn check_migrations(case: &Value) -> Result<(), String> {
    let uri = &case["uri"];
    let text = case["text"].as_str().unwrap();
    let open = notification(
        "textDocument/didOpen",
        json!({"textDocument": {"uri": uri, "languageId": "spq", "version": 1, "text": text}}),
    );
    let replies = run(std::slice::from_ref(&open));
    let diagnostics = &replies[0]["params"]["diagnostics"];
    let coded: Vec<&Value> = diagnostics
        .as_array()
        .into_iter()
        .flatten()
        .filter(|d| d.get("code").is_some())
        .collect();
    let codes: Vec<&Value> = coded.iter().map(|d| &d["code"]).collect();
    if json!(codes) != case["codes"] {
        return Err(format!("codes: want {}, got {codes:?}", case["codes"]));
    }
    let end = json!({"line": 0, "character": 0});
    let params = json!({
        "textDocument": {"uri": uri},
        "range": {"start": end, "end": end},
        "context": {"diagnostics": coded},
    });
    let replies = run(&[open, request(1, "textDocument/codeAction", params)]);
    let actions = replies.iter().find(|m| m["id"] == 1).ok_or("no reply")?;
    let actions = actions["result"].as_array().cloned().unwrap_or_default();
    let fixed = match actions.last() {
        Some(action) => apply(text, &action["edit"]["changes"][uri.as_str().unwrap()])?,
        None => text.to_string(),
    };
    if case["fixed"] != fixed {
        return Err(format!("fixed: want {}, got {fixed:?}", case["fixed"]));
    }
    Ok(())
}

fn check(case: &Value) -> Result<(), String> {
    if case.get("fixed").is_some() {
        return check_migrations(case);
    }
    let doc = json!({"uri": case["uri"], "languageId": "spq", "version": 1, "text": case["text"]});
    let mut messages = vec![
        request(1, "initialize", json!({"capabilities": {}})),
        notification("initialized", json!({})),
        notification("textDocument/didOpen", json!({"textDocument": doc})),
    ];
    if let Some(options) = case.get("options") {
        let params = json!({"textDocument": {"uri": case["uri"]}, "options": options});
        messages.push(request(2, "textDocument/formatting", params));
    }
    if let Some(position) = case.get("position") {
        let params = json!({"textDocument": {"uri": case["uri"]}, "position": position});
        for (id, method) in [(4, "completion"), (5, "hover"), (6, "signatureHelp")] {
            let method = format!("textDocument/{method}");
            messages.push(request(id, &method, params.clone()));
        }
    }
    messages.push(request(3, "shutdown", Value::Null));
    messages.push(notification("exit", Value::Null));
    let replies = run(&messages);

    if let Some(want) = case.get("diagnostics") {
        let got = replies
            .iter()
            .find(|m| m["method"] == "textDocument/publishDiagnostics")
            .ok_or("no diagnostics published")?;
        let got = &got["params"]["diagnostics"];
        if !matches(want, got) {
            return Err(format!("diagnostics: want {want}, got {got}"));
        }
    }
    if let Some(want) = case.get("formatted") {
        let got = replies
            .iter()
            .find(|m| m["id"] == 2)
            .ok_or("no reply to formatting")?;
        let got = &got["result"][0]["newText"];
        if want != got {
            return Err(format!("formatted: want {want}, got {got}"));
        }
    }
    let result = |id: i64| {
        let reply = replies.iter().find(|m| m["id"] == id);
        let result = reply.and_then(|m| m.get("result").or(Some(&Value::Null)));
        result.cloned().ok_or(format!("no reply to request {id}"))
    };
    if let Some(want) = case.get("completion") {
        let got = &result(4)?["items"];
        if !matches(want, got) {
            return Err(format!("completion: want {want}, got {got}"));
        }
    }
    if let Some(want) = case.get("hover") {
        let got = &result(5)?["contents"]["value"];
        if want != got {
            return Err(format!("hover: want {want}, got {got}"));
        }
    }
    if let Some(want) = case.get("signature") {
        let help = result(6)?;
        let signature = &help["signatures"][0];
        let active = help["activeParameter"].as_u64().unwrap_or(0);
        let got = match &help {
            Value::Null => Value::Null,
            _ => json!({
                "label": signature["label"],
                "activeParameter": active,
                "parameter": signature["parameters"][active as usize]["label"],
            }),
        };
        if !matches(want, &got) {
            return Err(format!("signature: want {want}, got {got}"));
        }
    }
    Ok(())
}

#[test]
fn conformance_cases() {
    let skip = std::env::var("LSP_SKIP_GO_DIFFERS").is_ok();
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../conformance/cases.json");
    let cases: Vec<Value> = serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
    let mut failures = Vec::new();
    for case in &cases {
        if skip && case.get("go_differs").is_some() {
            continue;
        }
        if let Err(e) = check(case) {
            failures.push(format!("{}: {e}", case["name"]));
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

#[test]
fn lifecycle() {
    let replies = run(&[
        request(1, "initialize", json!({"capabilities": {}})),
        request(2, "shutdown", Value::Null),
        notification("exit", Value::Null),
    ]);
    assert_eq!(replies.len(), 2);
    let init = &replies[0]["result"];
    assert_eq!(init["serverInfo"]["name"], "superdb-lsp");
    assert_eq!(init["capabilities"]["textDocumentSync"], 1);
    assert_eq!(init["capabilities"]["documentFormattingProvider"], true);
    assert_eq!(replies[1]["id"], 2);
}

/// Requests must always get a reply, which Go doesn't send for these.
#[test]
fn errors_get_replies() {
    if std::env::var("LSP_SKIP_GO_DIFFERS").is_ok() {
        return;
    }
    let replies = run(&[
        request(1, "no/such/method", json!({})),
        request(2, "textDocument/formatting", json!({"textDocument": 1})),
        notification("textDocument/didOpen", json!({"textDocument": 1})),
        request(3, "shutdown", Value::Null),
    ]);
    assert_eq!(replies.len(), 3);
    assert_eq!(replies[0]["error"]["code"], -32601);
    assert_eq!(replies[1]["error"]["code"], -32602);
    assert_eq!(replies[2].get("result"), Some(&Value::Null));
}

#[test]
fn change_replaces_the_document() {
    let uri = "file:///a.spq";
    let replies = run(&[
        notification(
            "textDocument/didOpen",
            json!({"textDocument": {"uri": uri, "version": 1, "text": "from t |"}}),
        ),
        notification(
            "textDocument/didChange",
            json!({"textDocument": {"uri": uri, "version": 2}, "contentChanges": [{"text": "from t"}]}),
        ),
    ]);
    assert_eq!(replies.len(), 2);
    let count = |i: usize| {
        replies[i]["params"]["diagnostics"]
            .as_array()
            .map_or(0, Vec::len)
    };
    assert_eq!((count(0), count(1)), (1, 0));
    assert_eq!(replies[1]["params"]["version"], 2);
}
