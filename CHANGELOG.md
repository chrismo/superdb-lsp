# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.6.0.2] - 2026-12-22

### Fixed
- Formatting a `.sup` file that ended partway through a cast, such as `2::(`, deleted the unfinished part. The file is now left unchanged

## [0.6.0.1] - 2026-12-22

### Fixed
- Formatting a `.sup` file with more than one value could overwrite earlier
  values with later ones, or crash the server
- Formatting a `.sup` file with an error deleted everything from the error on;
  the file is now left unchanged

### Changed
- `.sup` files with comments are no longer formatted, because formatting
  deleted the comments

## [0.6.0.0] - 2026-12-21

### Breaking
- `fusion_type()` is gone from completion, hover, and signature help; SuperDB
  v0.6.0 renamed it `super_type()`, and the type `fusion(T)` is now `super(T)`

### Added
- Synced with superdb/super v0.6.0 (commit b57661b). The parser now accepts
  v0.6.0 syntax, including expressions over aggregate functions
  (`aggregate avg_size:=sum(size)/count() by k`), `super(T)` types, and float
  literals like `1e6`
- Functions: `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `exp`, `pi`,
  `hash`, `get`, `deref`, `resolve`, and `super_type`. The new `put(table, row)`
  function isn't listed, because hover would show it for the `put` operator
- Aggregates: `median` and `quantile`, also in the TextMate grammar
- Migration diagnostics with fixes: `fusion_type(` → `super_type(` and
  `fusion(` → `super(`

### Changed
- `gen-builtins` includes the compiler-resolved `get`, `deref`, and `resolve` in
  its diff report

## [0.5.0.0] - 2026-12-06

Catches up from SuperDB v0.2.0 to v0.5.0, skipping v0.3.0 and v0.4.0. Upstream
moved from `github.com/brimdata/super` to `github.com/superdb/super` at v0.4.0.

### Breaking
- Functions removed upstream are gone from completion, hover, and signature help:
  `quiet()` (use `ok()`), `missing()` (use `not is_ok()`), `fields()` (use
  `paths()` or `keys()`), `ksuid()` (use `uuid()`), and two-argument `max(a, b)`
  and `min(a, b)` (use `greatest()` and `least()`; the aggregates remain)
- `has()` now takes a record and a field name; `has(x)` is `is_ok(x)`
- `unnest {x, arr}` was removed in v0.5.0; use `unnest arr with x`
- `time` was renamed `timestamp` in v0.4.0; `time` is now the unimplemented SQL
  time-of-day type

### Added
- Synced with superdb/super v0.5.0 (commit 1a3411e). The parser now accepts
  v0.5.0 syntax, including type assertions (`x.(int64)`), `match`
  expressions, `unnest ... with`, and materialized subqueries
- Functions: `greatest`, `least`, `ok`, `is_ok`, `keys`, `paths`, `uuid`,
  `json_stringify`, `defuse`, `superdefuse`, `optionize`, `supertypeof`,
  `upcast`, `downcast`, `named_type`, `sum_type`, `some`, `unwrap`, and the
  type constructors `array_type`, `set_type`, `map_type`, `record_type`,
  `union_type`, `option_type`, `error_type`, `fusion_type`, `enum_type`
- Aggregates: `array_agg`, `superfuse`, and `max`/`min` as aggregates
- Migration diagnostics with fixes: `has(x)` → `is_ok(x)`, `quiet(` → `ok(`,
  `missing(` → `not is_ok(`, `fields(` → `paths(`, `unblend(` → `defuse(`,
  two-argument `max`/`min` → `greatest`/`least`, `::time`/`<time>` →
  `::timestamp`/`<timestamp>`, and `unnest {x, arr}` → `unnest arr with x`.
  `ksuid()` is flagged without a fix
- Keywords and types from the v0.5.0 grammar (`match`, `option`, `fusion`,
  `uuid`, `int128`, `uint128`, `timestamp`, `date`, `none`, and others)
- TextMate: `distinct` and `infer` operators, `array_agg` and `superfuse`
  aggregates, and `uuid`, `int128`, `uint128` types

### Changed
- Go 1.27 (required by superdb/super v0.5.0). CI reads the Go version from
  `lsp/go.mod` instead of pinning 1.22
- `gen-builtins` reads `runtime/expr/` (moved from `runtime/sam/expr/`
  upstream), includes type constructors and `is_ok` in its diff report, no
  longer reports optional or variadic parameters as arity mismatches, and no
  longer emits a type twice when it is both a primitive and a SQL alias
- `smoke-test.sh` formats its summary as `tsv`; the `table` format was removed
  in SuperDB v0.4.0

### Fixed
- `round()` and `log()` signatures listed a second parameter that no release
  accepts; `compare()` and `grok()` were missing their optional third
  parameter
- `first` and `last` were listed as aggregates but don't exist in any release
- The function-style `time('...')` fix produced `::time`; it now produces
  `::timestamp`
- `info.plist` version, which was still 0.1.0.0

## [0.2.0.0] - 2026-03-01

### Changed
- Synced with brimdata/super v0.2.0
- Replaced manual grammar extraction with `go generate`
- Dropped Windows from release builds

### Added
- SQL type aliases: `character`, `character varying`, `double precision`
- Breaking change detection to `/sync` command

## [0.1.0.0] - 2026-01-30

### Added
- Function: `concat` (concatenate multiple strings)
- TextMate: `values` operator to syntax highlighting
- LSP patch version component for bug fixes between syncs

### Changed
- Version format: `<super-version>.<lsp-patch>` (e.g., `0.1.0.0`)
- Updated parser API from `ParseQuery` to `Parse` (matches upstream refactor)
- Synced with brimdata/super v0.1.0 release (commit e8764da)

## [0.51231.1] - 2026-01-04

### Added
- Keywords: `filter`, `map`
- Aggregates: `first`, `last` (as aggregate functions)
- SQL type aliases: `char`, `cidr`, `double`, `float`, `inet`, `int`, `integer`, `interval`, `real`, `varchar`

### Changed
- `dcount()` return type from `uint64` to `int64` (matches upstream)
- Version now includes brimdata/super commit SHA as semver build metadata (e.g., `0.51231.0+5ea0cb5d`)

### Fixed
- Renamed TextMate bundle from `.tmb` to `.tmbundle` to fix "unknown format" error in editors

## [0.51224.2] - 2025-12-27

### Added
- SUP data file parsing with real syntax validation using `sup.Parser`
- SUP data file formatting with pretty-printing using `sup.Formatter`
- Diagnostics for invalid data syntax in `.sup` files
- Support for multiple values per data file
- Support for complex data types (arrays, nested records, timestamps, IPs, etc.)

### Changed
- `.sup` files now get parsed as data instead of being skipped entirely

## [0.51224.1] - 2025-12-24

### Added
- Patch version component to version format (0.YMMDD.P)

## [0.51224.0] - 2025-12-24

### Added
- Initial LSP implementation with diagnostics, completion, hover, signature help
- Document formatting for SuperSQL queries
- Skip diagnostics for `.sup` data files (treated as data, not queries)
- Golden tests for formatting
