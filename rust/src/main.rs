mod builtins;
mod completion;
mod data;
mod format;
mod hover;
mod migration;
mod query;
mod query_format;
mod server;
mod signature;
mod text;
mod tokens;
mod transport;

use std::io;
use std::process::ExitCode;

/// The superdb/super commit this build parses with; matches `rev` in Cargo.toml.
const SUPER_COMMIT: &str = "5c01111";

fn main() -> ExitCode {
    if matches!(std::env::args().nth(1).as_deref(), Some("--version" | "-v")) {
        println!("superdb-lsp {}+{SUPER_COMMIT}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    match server::Server::default().run(&mut io::stdin().lock(), &mut io::stdout().lock()) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("superdb-lsp: {e}");
            ExitCode::FAILURE
        }
    }
}
