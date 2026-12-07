module github.com/superdb/superdb-lsp/lsp

go 1.27

require (
	github.com/BurntSushi/toml v1.6.0
	github.com/superdb/super v0.5.0
)

require (
	github.com/x448/float16 v0.8.4 // indirect
	golang.org/x/sys v0.47.0 // indirect
	golang.org/x/text v0.41.0 // indirect
)

replace github.com/superdb/super v0.5.0 => ../_deps/super
