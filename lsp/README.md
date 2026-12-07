# SuperDB LSP Server

Language Server Protocol (LSP) implementation for SuperSQL (SPQ), providing real-time diagnostics and code completion for SuperDB queries.

## Features

- **Diagnostics**: Real-time syntax error detection using the superdb/super parser
- **Code Completion**: Intelligent suggestions for:
  - Keywords (SQL: `select`, `from`, `where`, `join`, `group`, `order`, etc.)
  - Operators (`sort`, `where`, `values`, `summarize`, `cut`, `put`, etc.)
  - Functions (`abs`, `ceil`, `floor`, `len`, `split`, `upper`, `cast`, etc.)
  - Aggregate functions (`count`, `sum`, `avg`, `max`, `min`, `collect`, etc.)
  - Types (`int64`, `string`, `bool`, `timestamp`, `duration`, `uuid`, etc.)
- **Hover**: Documentation on hover for keywords, functions, operators, types, and aggregates
- **Signature Help**: Function parameter hints with documentation as you type
- **Formatting**: Auto-format queries with configurable options (tab size, spaces vs tabs)

## Grammar Synchronization

The LSP server's keyword, function, operator, and type lists are synchronized with [superdb/super](https://github.com/superdb/super):

| Source File | Provides | Why |
|-------------|----------|-----|
| `compiler/parser/parser.peg` | Keywords, operators, types | PEG grammar defines language syntax |
| `runtime/expr/function/function.go` | Scalar functions | Function names registered at runtime |
| `runtime/expr/function/typecons.go` | Type constructors | `array_type()`, `record_type()`, ... |
| `runtime/expr/agg/agg.go` | Aggregate functions | Aggregates registered separately |

These files can be updated independently, so version reflects the latest change to any of them.

Last synchronized: November 25, 2026 (superdb/super v0.5.0)

## Installation

### Prerequisites

- Go 1.22 or later

### Building from Source

```bash
cd lsp
go build -o superdb-lsp .
```

This produces a `superdb-lsp` binary in the current directory.

### Installing Globally

```bash
go install github.com/superdb/superdb-lsp/lsp@latest
```

## Usage

The LSP server communicates via stdin/stdout using the Language Server Protocol.

### Quick Test

Try the LSP without editor setup:

```bash
# Build and send an initialize request
make build
printf 'Content-Length: 58\r\n\r\n{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}' \
  | lsp/lsp 2>/dev/null
```

You should see a JSON response with `capabilities` and `serverInfo`.

For a full smoke test that exercises diagnostics, completion, hover,
formatting, and shutdown:

```bash
make build && lsp/smoke-test.sh
```

### VS Code

Use a generic LSP client extension like [glspc](https://marketplace.visualstudio.com/items?itemName=APerezMuñoz.lsp-client).

Add to your `settings.json`:

```json
{
  "glspc.serverCommand": "/path/to/superdb-lsp",
  "glspc.languageId": "spq"
}
```

### Neovim (with nvim-lspconfig)

```lua
local lspconfig = require('lspconfig')
local configs = require('lspconfig.configs')

if not configs.superdb then
  configs.superdb = {
    default_config = {
      cmd = { '/path/to/superdb-lsp' },
      filetypes = { 'spq', 'supersql' },
      root_dir = function(fname)
        return lspconfig.util.find_git_ancestor(fname) or vim.fn.getcwd()
      end,
      settings = {},
    },
  }
end

lspconfig.superdb.setup{}
```

### Sublime Text (with LSP package)

Add to `LSP.sublime-settings`:

```json
{
  "clients": {
    "superdb": {
      "enabled": true,
      "command": ["/path/to/superdb-lsp"],
      "selector": "source.spq"
    }
  }
}
```

### Emacs (with lsp-mode)

```elisp
(require 'lsp-mode)

(add-to-list 'lsp-language-id-configuration '(spq-mode . "spq"))

(lsp-register-client
 (make-lsp-client
  :new-connection (lsp-stdio-connection '("/path/to/superdb-lsp"))
  :major-modes '(spq-mode)
  :server-id 'superdb-lsp))
```

### Helix

Add to `~/.config/helix/languages.toml`:

```toml
[[language]]
name = "spq"
scope = "source.spq"
file-types = ["spq"]
language-servers = ["superdb-lsp"]

[language-server.superdb-lsp]
command = "/path/to/superdb-lsp"
```

## LSP Capabilities

### Supported Methods

| Method | Description |
|--------|-------------|
| `initialize` | Handshake with capabilities negotiation |
| `initialized` | Confirmation of initialization |
| `shutdown` | Graceful shutdown request |
| `exit` | Server termination |
| `textDocument/didOpen` | Document opened notification |
| `textDocument/didChange` | Document changed notification |
| `textDocument/didClose` | Document closed notification |
| `textDocument/completion` | Code completion request |
| `textDocument/hover` | Hover documentation request |
| `textDocument/signatureHelp` | Function signature help request |
| `textDocument/formatting` | Document formatting request |

### Server Capabilities

- **Text Document Sync**: Full document sync (mode 1)
- **Completion Provider**: Triggered by `.`, `|`, `(`, `:`, `=`
- **Hover Provider**: Documentation for keywords, functions, types, operators
- **Signature Help Provider**: Triggered by `(` and `,`
- **Document Formatting Provider**: Formats queries with configurable options

## Development

### Running Tests

```bash
cd lsp
go test -v
```

### Debug Mode

The server logs to stderr, so you can capture logs:

```bash
./superdb-lsp 2> lsp.log
```

## Architecture

```
lsp/
├── main.go                # Entry point and server loop
├── protocol.go            # LSP protocol types
├── handlers.go            # Request/notification handlers
├── diagnostics.go         # Query parsing and diagnostics
├── data_diagnostics.go    # SUP data file diagnostics
├── completion.go          # Completion item generation
├── hover.go               # Hover documentation
├── signature.go           # Function signature help
├── format.go              # Query formatting
├── data_format.go         # SUP data file formatting
├── builtins.go            # Builtin registry and types
├── grammar_generated.go   # Generated from PEG grammar (go generate)
├── migration.go           # Grammar migration helpers
├── version.go             # Version constants
├── server_test.go         # Test harness
├── format_golden_test.go  # Golden file tests for formatting
└── go.mod                 # Go module definition
```

## SuperSQL Reference

### Core Keywords
`const`, `file`, `from`, `func`, `let`, `op`, `this`, `type`

### SQL Keywords
`select`, `as`, `by`, `where`, `group`, `having`, `order`, `limit`, `offset`, `with`, `distinct`, `all`, `aggregate`

### Join Keywords
`join`, `inner`, `left`, `right`, `outer`, `full`, `cross`, `anti`, `on`, `using`

### Logic Keywords
`and`, `or`, `not`, `in`, `like`, `is`, `between`

### Control Flow
`case`, `when`, `then`, `else`, `end`, `default`

### Literals
`true`, `false`, `null`

### Other Keywords
`asc`, `at`, `call`, `cast`, `desc`, `enum`, `error`, `exists`, `extract`, `filter`, `fn`, `for`, `lambda`, `map`, `materialized`, `nulls`, `first`, `last`, `ordinality`, `pragma`, `recursive`, `shape`, `shapes`, `substring`, `union`, `value`

### Operators
`assert`, `call`, `count`, `cut`, `debug`, `distinct`, `drop`, `fork`, `from`, `fuse`, `head`, `infer`, `join`, `load`, `merge`, `output`, `pass`, `put`, `rename`, `search`, `shapes`, `skip`, `sort`, `switch`, `tail`, `top`, `uniq`, `unnest`, `values`, `where`

### Functions
`abs`, `array_type`, `base64`, `bucket`, `cast`, `ceil`, `cidr_match`, `coalesce`, `compare`, `concat`, `date_part`, `defuse`, `downcast`, `enum_type`, `error`, `error_type`, `flatten`, `floor`, `fusion_type`, `greatest`, `grep`, `grok`, `has`, `has_error`, `hex`, `is`, `is_error`, `is_ok`, `join`, `json_stringify`, `keys`, `kind`, `least`, `len`, `length`, `levenshtein`, `log`, `lower`, `map_type`, `named_type`, `nameof`, `nest_dotted`, `network_of`, `now`, `nullif`, `ok`, `option_type`, `optionize`, `parse_sup`, `parse_uri`, `paths`, `position`, `pow`, `record_type`, `regexp`, `regexp_replace`, `replace`, `round`, `set_type`, `some`, `split`, `sqrt`, `strftime`, `sum_type`, `superdefuse`, `supertypeof`, `trim`, `typename`, `typeof`, `under`, `unflatten`, `union_type`, `unwrap`, `upcast`, `upper`, `uuid`

### Aggregates
`and`, `any`, `array_agg`, `avg`, `collect`, `collect_map`, `count`, `dcount`, `fuse`, `max`, `min`, `or`, `sum`, `superfuse`, `union`

### Types
`all`, `bool`, `bytes`, `date`, `duration`, `float16`, `float32`, `float64`, `geography`, `geometry`, `int128`, `int16`, `int32`, `int64`, `int8`, `interval`, `ip`, `missing`, `net`, `none`, `null`, `string`, `time`, `timestamp`, `timestamp_ntz`, `type`, `uint128`, `uint16`, `uint32`, `uint64`, `uint8`, `uuid`

### SQL Type Aliases
`bigint`, `boolean`, `bytea`, `char`, `character`, `character varying`, `cidr`, `double precision`, `float`, `inet`, `int`, `integer`, `real`, `smallint`, `text`, `timestamp with time zone`, `timestamp without time zone`, `timestamptz`, `varchar`

## Roadmap

### Current Status

| Feature | LSP Method | Status |
|---------|------------|--------|
| **Diagnostics** | `textDocument/publishDiagnostics` | :white_check_mark: Implemented |
| **Completion** | `textDocument/completion` | :white_check_mark: Implemented |
| **Hover** | `textDocument/hover` | :white_check_mark: Implemented |
| **Signature Help** | `textDocument/signatureHelp` | :white_check_mark: Implemented |
| **Formatting** | `textDocument/formatting` | :white_check_mark: Implemented |

### Planned Features

#### Navigation
| Feature | LSP Method | Description |
|---------|------------|-------------|
| **Go to Definition** | `textDocument/definition` | Jump to func/type/const declarations |
| **Document Symbols** | `textDocument/documentSymbol` | File outline showing funcs, types, consts |

#### References & Refactoring
| Feature | LSP Method | Description |
|---------|------------|-------------|
| **Find References** | `textDocument/references` | Find all usages of a symbol |
| **Rename** | `textDocument/rename` | Rename symbol across file(s) |
| **Code Actions** | `textDocument/codeAction` | Quick fixes, refactors |

#### Advanced
| Feature | LSP Method | Description |
|---------|------------|-------------|
| **Semantic Tokens** | `textDocument/semanticTokens` | Richer highlighting than lexer (e.g., distinguish local vs global) |
| **Folding Ranges** | `textDocument/foldingRange` | Server-driven code folding |
| **Inlay Hints** | `textDocument/inlayHint` | Inline type annotations |

### Testing Strategy

LSP features require integration tests with real filesystem (not IntelliJ's in-memory TempFileSystem). Test categories:

1. **Protocol tests** - Verify JSON-RPC request/response handling
2. **Handler tests** - Unit test each LSP method handler
3. **Integration tests** - End-to-end with sample `.spq` files

## License

See the repository root for license information.
