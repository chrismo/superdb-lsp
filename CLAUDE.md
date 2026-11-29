# CLAUDE.md

Project-specific instructions for Claude Code.

## Commit Messages

Follow standard git commit conventions:
- Subject line: max 50 characters, imperative mood
- Body: wrap at 72 characters
- Blank line between subject and body

Example:
```
Fix parser import for new API

Update from ParseQuery to Parse to match the
renamed function in brimdata/super.
```

## Synchronization

Syncing to a new upstream superdb/super release (grammar, builtins,
TextMate bundle, Go dependency, version) is part of the `superdb-release`
skill in the superkit repo (`.claude/skills/superdb-release/SKILL.md`),
which coordinates the upgrade across superkit, superdb-mcp, this repo and
asdf-superdb.

## Testing

Always run tests before committing LSP changes:
```bash
cd lsp && go build -v && go test -v
```
