use std::collections::HashMap;
use std::io::{self, BufRead, Write};
use std::process::ExitCode;

use serde::Deserialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::format::Options;
use crate::text::{Position, Range, offset, position};
use crate::{completion, data, hover, migration, query, query_format, signature, transport};

const PARSE_ERROR: i32 = -32700;
const METHOD_NOT_FOUND: i32 = -32601;
const INVALID_PARAMS: i32 = -32602;

#[derive(Deserialize)]
struct Message {
    id: Option<Value>,
    #[serde(default)]
    method: String,
    #[serde(default)]
    params: Value,
}

struct RpcError {
    code: i32,
    message: String,
}

#[derive(Deserialize)]
struct Document {
    uri: String,
    #[serde(default)]
    version: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DidOpen {
    text_document: OpenDocument,
}

#[derive(Deserialize)]
struct OpenDocument {
    #[serde(flatten)]
    document: Document,
    text: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DidChange {
    text_document: Document,
    content_changes: Vec<Change>,
}

#[derive(Deserialize)]
struct Change {
    text: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct DidClose {
    text_document: Document,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Formatting {
    text_document: Document,
    options: Options,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct AtPosition {
    text_document: Document,
    position: Position,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CodeAction {
    text_document: Document,
    context: CodeActionContext,
}

#[derive(Deserialize)]
struct CodeActionContext {
    diagnostics: Vec<migration::Requested>,
}

fn parse_params<T: DeserializeOwned>(params: Value) -> Result<T, RpcError> {
    serde_json::from_value(params).map_err(|e| RpcError {
        code: INVALID_PARAMS,
        message: e.to_string(),
    })
}

#[derive(Default)]
pub struct Server {
    documents: HashMap<String, String>,
    shutdown: bool,
}

impl Server {
    pub fn run(
        mut self,
        input: &mut impl BufRead,
        output: &mut impl Write,
    ) -> io::Result<ExitCode> {
        while let Some(body) = transport::read(input)? {
            let message: Message = match serde_json::from_slice(&body) {
                Ok(message) => message,
                Err(e) => {
                    let error = json!({"code": PARSE_ERROR, "message": e.to_string()});
                    let reply = json!({"jsonrpc": "2.0", "id": null, "error": error});
                    transport::write(output, &reply)?;
                    continue;
                }
            };
            if message.method == "exit" {
                return Ok(if self.shutdown {
                    ExitCode::SUCCESS
                } else {
                    ExitCode::FAILURE
                });
            }
            let reply = match message.id {
                Some(id) => Some(match self.request(&message.method, message.params) {
                    Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
                    Err(e) => {
                        let error = json!({"code": e.code, "message": e.message});
                        json!({"jsonrpc": "2.0", "id": id, "error": error})
                    }
                }),
                None => self
                    .notification(&message.method, message.params)
                    .unwrap_or_else(|e| {
                        eprintln!("superdb-lsp: {}: {}", message.method, e.message);
                        None
                    }),
            };
            if let Some(reply) = reply {
                transport::write(output, &reply)?;
            }
        }
        Ok(ExitCode::SUCCESS)
    }

    fn request(&mut self, method: &str, params: Value) -> Result<Value, RpcError> {
        match method {
            "initialize" => Ok(json!({
                "capabilities": {
                    "textDocumentSync": 1,
                    "documentFormattingProvider": true,
                    "completionProvider": {"triggerCharacters": [".", "|", "(", ":", "="]},
                    "hoverProvider": true,
                    "codeActionProvider": {"codeActionKinds": ["quickfix", "source.fixAll"]},
                    "signatureHelpProvider": {
                        "triggerCharacters": ["(", ","],
                        "retriggerCharacters": [","],
                    },
                },
                "serverInfo": {"name": "superdb-lsp", "version": env!("CARGO_PKG_VERSION")},
            })),
            "shutdown" => {
                self.shutdown = true;
                Ok(Value::Null)
            }
            "textDocument/formatting" => Ok(self.format(&parse_params(params)?)),
            "textDocument/codeAction" => {
                let params: CodeAction = parse_params(params)?;
                let uri = &params.text_document.uri;
                let text = self.documents.get(uri).filter(|_| !data::is_data_file(uri));
                let actions = text.map_or_else(Vec::new, |text| {
                    migration::actions(uri, text, &params.context.diagnostics)
                });
                Ok(json!(actions))
            }
            "textDocument/completion" => {
                let params = parse_params(params)?;
                let items = self
                    .locate(&params)
                    .map_or_else(Vec::new, |(text, offset)| {
                        completion::complete(text, offset)
                    });
                Ok(json!({"isIncomplete": false, "items": items}))
            }
            "textDocument/hover" => {
                let params = parse_params(params)?;
                let hover = self
                    .locate(&params)
                    .and_then(|(text, offset)| hover::hover(text, offset));
                Ok(hover.map_or(
                    Value::Null,
                    |value| json!({"contents": {"kind": "markdown", "value": value}}),
                ))
            }
            "textDocument/signatureHelp" => {
                let params = parse_params(params)?;
                let help = self
                    .locate(&params)
                    .and_then(|(text, offset)| signature::help(text, offset));
                Ok(json!(help))
            }
            _ => Err(RpcError {
                code: METHOD_NOT_FOUND,
                message: format!("unknown method: {method}"),
            }),
        }
    }

    fn notification(&mut self, method: &str, params: Value) -> Result<Option<Value>, RpcError> {
        match method {
            "textDocument/didOpen" => {
                let DidOpen { text_document } = parse_params(params)?;
                Ok(Some(
                    self.update(text_document.document, text_document.text),
                ))
            }
            "textDocument/didChange" => {
                let mut params: DidChange = parse_params(params)?;
                // Each change is the whole document (textDocumentSync 1).
                let change = params.content_changes.pop();
                Ok(change.map(|c| self.update(params.text_document, c.text)))
            }
            "textDocument/didClose" => {
                let params: DidClose = parse_params(params)?;
                self.documents.remove(&params.text_document.uri);
                Ok(None)
            }
            _ => Ok(None),
        }
    }

    fn update(&mut self, document: Document, text: String) -> Value {
        let Document { uri, version } = document;
        let diagnostics = if data::is_data_file(&uri) {
            data::diagnostics(&text)
        } else {
            query::diagnostics(&text)
        };
        let params = json!({"uri": uri, "version": version, "diagnostics": diagnostics});
        self.documents.insert(uri, text);
        json!({
            "jsonrpc": "2.0",
            "method": "textDocument/publishDiagnostics",
            "params": params,
        })
    }

    fn locate(&self, params: &AtPosition) -> Option<(&str, usize)> {
        let text = self.documents.get(&params.text_document.uri)?;
        Some((text, offset(text, params.position)?))
    }

    fn format(&self, params: &Formatting) -> Value {
        let uri = &params.text_document.uri;
        let Some(text) = self.documents.get(uri) else {
            return json!([]);
        };
        let formatted = if data::is_data_file(uri) {
            data::format(text, &params.options)
        } else {
            query_format::format(text, &params.options)
        };
        match formatted {
            Some(formatted) if formatted != *text => {
                let start = Position {
                    line: 0,
                    character: 0,
                };
                let end = position(text, text.len());
                json!([{"range": Range { start, end }, "newText": formatted}])
            }
            _ => json!([]),
        }
    }
}
