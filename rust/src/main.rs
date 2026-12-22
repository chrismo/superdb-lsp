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

/// Counts LSP releases for one super version. Reset it when that changes.
const LSP_PATCH: u32 = 0;

/// Returns e.g. "0.7.0.1+5c01111", or "0.7.0-dev+5c01111" before a release.
fn version(super_version: &str) -> String {
    if super_version.contains('-') {
        format!("{super_version}+{SUPER_COMMIT}")
    } else {
        format!("{super_version}.{LSP_PATCH}+{SUPER_COMMIT}")
    }
}

fn main() -> ExitCode {
    if matches!(std::env::args().nth(1).as_deref(), Some("--version" | "-v")) {
        println!("superdb-lsp {}", version(env!("CARGO_PKG_VERSION")));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_releases_have_a_patch() {
        assert_eq!(
            version("0.7.0"),
            format!("0.7.0.{LSP_PATCH}+{SUPER_COMMIT}")
        );
        assert_eq!(version("0.7.0-dev"), format!("0.7.0-dev+{SUPER_COMMIT}"));
    }

    #[test]
    fn commit_matches_the_dependencies() {
        let rev = format!("rev = \"{SUPER_COMMIT}\"");
        assert_eq!(include_str!("../Cargo.toml").matches(&rev).count(), 2);
    }
}
