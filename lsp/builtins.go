package main

//go:generate sh -c "cd ../scripts/gen-builtins && go run . $PWD"

// builtins.go - Registry of SuperSQL language elements
// Keywords, operators, and types are auto-generated in grammar_generated.go.
// Functions and aggregates (with docs/signatures) are maintained here.

// BuiltinKind categorizes language elements
type BuiltinKind int

const (
	KindKeyword BuiltinKind = iota
	KindOperator
	KindFunction
	KindAggregate
	KindType
)

// Builtin represents a language element with all its metadata
type Builtin struct {
	Name       string
	Kind       BuiltinKind
	Brief      string     // Short description for completion
	Doc        string     // Full documentation for hover
	Signature  string     // Function signature (for functions/aggregates)
	Parameters []ParamDef // Parameter definitions (for signature help)
}

// ParamDef defines a function parameter
type ParamDef struct {
	Name string
	Doc  string
}

// Registry holds all builtins indexed for fast lookup
type Registry struct {
	byName map[string]*Builtin
	byKind map[BuiltinKind][]*Builtin
}

// Lookup finds a builtin by name (case-insensitive)
func (r *Registry) Lookup(name string) *Builtin {
	return r.byName[toLower(name)]
}

// ByKind returns all builtins of a given kind
func (r *Registry) ByKind(kind BuiltinKind) []*Builtin {
	return r.byKind[kind]
}

// Keywords returns all keywords
func (r *Registry) Keywords() []*Builtin { return r.byKind[KindKeyword] }

// Operators returns all operators
func (r *Registry) Operators() []*Builtin { return r.byKind[KindOperator] }

// Functions returns all functions
func (r *Registry) Functions() []*Builtin { return r.byKind[KindFunction] }

// Aggregates returns all aggregates
func (r *Registry) Aggregates() []*Builtin { return r.byKind[KindAggregate] }

// Types returns all types
func (r *Registry) Types() []*Builtin { return r.byKind[KindType] }

// Builtins is the global registry instance
var Builtins = buildRegistry()

func buildRegistry() *Registry {
	r := &Registry{
		byName: make(map[string]*Builtin),
		byKind: make(map[BuiltinKind][]*Builtin),
	}
	// Generated: keywords, types, operators
	for i := range grammarBuiltins {
		b := &grammarBuiltins[i]
		r.byName[toLower(b.Name)] = b
		r.byKind[b.Kind] = append(r.byKind[b.Kind], b)
	}
	// Manual: functions, aggregates (with docs/signatures)
	for i := range allBuiltins {
		b := &allBuiltins[i]
		r.byName[toLower(b.Name)] = b
		r.byKind[b.Kind] = append(r.byKind[b.Kind], b)
	}
	return r
}

func toLower(s string) string {
	// Fast ASCII lowercase
	b := make([]byte, len(s))
	for i := 0; i < len(s); i++ {
		c := s[i]
		if c >= 'A' && c <= 'Z' {
			c += 'a' - 'A'
		}
		b[i] = c
	}
	return string(b)
}

// allBuiltins contains functions and aggregates with human-written
// docs and signatures. Keywords, operators, and types are in
// grammar_generated.go (auto-generated from the PEG grammar).
var allBuiltins = []Builtin{
	// =========================================================================
	// FUNCTIONS (scalar functions)
	// =========================================================================

	{
		Name: "abs", Kind: KindFunction,
		Brief: "Absolute value", Doc: "Returns the absolute value of a number",
		Signature:  "abs(value: number) -> number",
		Parameters: []ParamDef{{Name: "value", Doc: "Numeric value"}},
	},
	{
		Name: "base64", Kind: KindFunction,
		Brief: "Base64 encode/decode", Doc: "Encode or decode base64 data",
		Signature:  "base64(value: bytes|string) -> string",
		Parameters: []ParamDef{{Name: "value", Doc: "Value to encode/decode"}},
	},
	{
		Name: "bucket", Kind: KindFunction,
		Brief: "Bucket values into ranges", Doc: "Bucket numeric values into fixed-size ranges",
		Signature:  "bucket(value: number, size: number) -> number",
		Parameters: []ParamDef{{Name: "value", Doc: "Value to bucket"}, {Name: "size", Doc: "Bucket size"}},
	},
	{
		Name: "ceil", Kind: KindFunction,
		Brief: "Ceiling function", Doc: "Round up to the nearest integer",
		Signature:  "ceil(value: number) -> number",
		Parameters: []ParamDef{{Name: "value", Doc: "Numeric value"}},
	},
	{
		Name: "cidr_match", Kind: KindFunction,
		Brief: "Match IP against CIDR", Doc: "Check if an IP address matches a CIDR network",
		Signature:  "cidr_match(network: net, ip: ip) -> bool",
		Parameters: []ParamDef{{Name: "network", Doc: "CIDR network"}, {Name: "ip", Doc: "IP address to check"}},
	},
	{
		Name: "coalesce", Kind: KindFunction,
		Brief: "First non-null value", Doc: "Return the first non-null value from arguments",
		Signature:  "coalesce(value: any, ...) -> any",
		Parameters: []ParamDef{{Name: "value", Doc: "Values to check"}},
	},
	{
		Name: "concat", Kind: KindFunction,
		Brief: "Concatenate strings", Doc: "Concatenate multiple strings into one",
		Signature:  "concat(values: string, ...) -> string",
		Parameters: []ParamDef{{Name: "values", Doc: "Strings to concatenate"}},
	},
	{
		Name: "compare", Kind: KindFunction,
		Brief: "Compare values even when types vary", Doc: "Compare two values of any type, returning -1, 0, or 1. nullsMax (default true) sorts null after all other values.",
		Signature:  "compare(a: any, b: any, nullsMax?: bool) -> int64",
		Parameters: []ParamDef{{Name: "a", Doc: "First value"}, {Name: "b", Doc: "Second value"}, {Name: "nullsMax", Doc: "Sort null after other values (default: true)"}},
	},
	{
		Name: "date_part", Kind: KindFunction,
		Brief: "Extract date component", Doc: "Extract a component (year, month, day, etc.) from a timestamp",
		Signature:  "date_part(part: string, time: time) -> int64",
		Parameters: []ParamDef{{Name: "part", Doc: "Part name (year, month, day, hour, minute, second)"}, {Name: "time", Doc: "Timestamp value"}},
	},
	{
		Name: "flatten", Kind: KindFunction,
		Brief: "Flatten nested records", Doc: "Flatten nested record structure into dotted field names",
		Signature:  "flatten(record: record) -> record",
		Parameters: []ParamDef{{Name: "record", Doc: "Record to flatten"}},
	},
	{
		Name: "floor", Kind: KindFunction,
		Brief: "Floor function", Doc: "Round down to the nearest integer",
		Signature:  "floor(value: number) -> number",
		Parameters: []ParamDef{{Name: "value", Doc: "Numeric value"}},
	},
	{
		Name: "grep", Kind: KindFunction,
		Brief: "Search with pattern", Doc: "Search for a pattern in a value",
		Signature:  "grep(pattern: string|regexp, value: any) -> bool",
		Parameters: []ParamDef{{Name: "pattern", Doc: "Search pattern"}, {Name: "value", Doc: "Value to search"}},
	},
	{
		Name: "grok", Kind: KindFunction,
		Brief: "Parse with grok pattern", Doc: "Parse a string using a grok pattern, optionally with extra pattern definitions",
		Signature:  "grok(pattern: string, value: string, definitions?: string) -> record",
		Parameters: []ParamDef{{Name: "pattern", Doc: "Grok pattern"}, {Name: "value", Doc: "String to parse"}, {Name: "definitions", Doc: "Additional pattern definitions, one per line"}},
	},
	{
		Name: "has", Kind: KindFunction,
		Brief: "Check if field exists", Doc: "Check if a record has a specific field",
		Signature:  "has(record: record, field: string) -> bool",
		Parameters: []ParamDef{{Name: "record", Doc: "Record to check"}, {Name: "field", Doc: "Field name"}},
	},
	{
		Name: "has_error", Kind: KindFunction,
		Brief: "Check for error", Doc: "Check if a value contains a nested error",
		Signature:  "has_error(value: any) -> bool",
		Parameters: []ParamDef{{Name: "value", Doc: "Value to check"}},
	},
	{
		Name: "hex", Kind: KindFunction,
		Brief: "Hexadecimal conversion", Doc: "Convert bytes or string to hexadecimal",
		Signature:  "hex(value: bytes|string) -> string",
		Parameters: []ParamDef{{Name: "value", Doc: "Value to convert"}},
	},
	{
		Name: "is", Kind: KindFunction,
		Brief: "Type check function", Doc: "Check if a value is of a specific type",
		Signature:  "is(value: any, type: type) -> bool",
		Parameters: []ParamDef{{Name: "value", Doc: "Value to check"}, {Name: "type", Doc: "Type to check against"}},
	},
	{
		Name: "is_error", Kind: KindFunction,
		Brief: "Check if value is error", Doc: "Check if a value is an error",
		Signature:  "is_error(value: any) -> bool",
		Parameters: []ParamDef{{Name: "value", Doc: "Value to check"}},
	},
	{
		Name: "join", Kind: KindFunction,
		Brief: "Join strings", Doc: "Join an array of strings with a separator",
		Signature:  "join(array: [string], sep: string) -> string",
		Parameters: []ParamDef{{Name: "array", Doc: "Array of strings"}, {Name: "sep", Doc: "Separator"}},
	},
	{
		Name: "kind", Kind: KindFunction,
		Brief: "Get value kind", Doc: "Return the kind of a value (primitive, record, array, etc.)",
		Signature:  "kind(value: any) -> string",
		Parameters: []ParamDef{{Name: "value", Doc: "Value to check"}},
	},
	{
		Name: "len", Kind: KindFunction,
		Brief: "Length of value", Doc: "Return the length of a string, bytes, or array",
		Signature:  "len(value: string|bytes|array) -> int64",
		Parameters: []ParamDef{{Name: "value", Doc: "Value to measure"}},
	},
	{
		Name: "length", Kind: KindFunction,
		Brief: "Length of value (alias)", Doc: "Return the length of a string, bytes, or array (alias for len)",
		Signature:  "length(value: string|bytes|array) -> int64",
		Parameters: []ParamDef{{Name: "value", Doc: "Value to measure"}},
	},
	{
		Name: "levenshtein", Kind: KindFunction,
		Brief: "Levenshtein distance", Doc: "Calculate the Levenshtein edit distance between two strings",
		Signature:  "levenshtein(a: string, b: string) -> int64",
		Parameters: []ParamDef{{Name: "a", Doc: "First string"}, {Name: "b", Doc: "Second string"}},
	},
	{
		Name: "log", Kind: KindFunction,
		Brief: "Natural logarithm", Doc: "Return the natural logarithm of a number",
		Signature:  "log(value: number) -> float64",
		Parameters: []ParamDef{{Name: "value", Doc: "Numeric value"}},
	},
	{
		Name: "lower", Kind: KindFunction,
		Brief: "Convert to lowercase", Doc: "Convert a string to lowercase",
		Signature:  "lower(value: string) -> string",
		Parameters: []ParamDef{{Name: "value", Doc: "String to convert"}},
	},
	{
		Name: "nameof", Kind: KindFunction,
		Brief: "Get type name", Doc: "Return the name of a value's type",
		Signature:  "nameof(value: any) -> string",
		Parameters: []ParamDef{{Name: "value", Doc: "Value to check"}},
	},
	{
		Name: "nest_dotted", Kind: KindFunction,
		Brief: "Nest dotted field names", Doc: "Convert dotted field names into nested records",
		Signature:  "nest_dotted(record: record) -> record",
		Parameters: []ParamDef{{Name: "record", Doc: "Record with dotted names"}},
	},
	{
		Name: "network_of", Kind: KindFunction,
		Brief: "Get network from IP", Doc: "Get the network address from an IP and mask",
		Signature:  "network_of(ip: ip, mask: net) -> net",
		Parameters: []ParamDef{{Name: "ip", Doc: "IP address"}, {Name: "mask", Doc: "Network mask"}},
	},
	{
		Name: "now", Kind: KindFunction,
		Brief: "Current timestamp", Doc: "Return the current timestamp",
		Signature:  "now() -> time",
		Parameters: []ParamDef{},
	},
	{
		Name: "nullif", Kind: KindFunction,
		Brief: "Return null if equal", Doc: "Return null if two values are equal, otherwise return the first value",
		Signature:  "nullif(a: any, b: any) -> any",
		Parameters: []ParamDef{{Name: "a", Doc: "First value"}, {Name: "b", Doc: "Value to compare"}},
	},
	{
		Name: "parse_sup", Kind: KindFunction,
		Brief: "Parse Super format", Doc: "Parse a string in Super format",
		Signature:  "parse_sup(value: string) -> any",
		Parameters: []ParamDef{{Name: "value", Doc: "String to parse"}},
	},
	{
		Name: "parse_uri", Kind: KindFunction,
		Brief: "Parse URI string", Doc: "Parse a URI string into its components",
		Signature:  "parse_uri(uri: string) -> record",
		Parameters: []ParamDef{{Name: "uri", Doc: "URI to parse"}},
	},
	{
		Name: "position", Kind: KindFunction,
		Brief: "Find substring position", Doc: "Find the position of a substring in a string",
		Signature:  "position(substr: string, str: string) -> int64",
		Parameters: []ParamDef{{Name: "substr", Doc: "Substring to find"}, {Name: "str", Doc: "String to search"}},
	},
	{
		Name: "pow", Kind: KindFunction,
		Brief: "Power function", Doc: "Calculate base raised to the power of exponent",
		Signature:  "pow(base: number, exp: number) -> number",
		Parameters: []ParamDef{{Name: "base", Doc: "Base value"}, {Name: "exp", Doc: "Exponent"}},
	},
	{
		Name: "regexp", Kind: KindFunction,
		Brief: "Regular expression match", Doc: "Match a string against a regular expression",
		Signature:  "regexp(pattern: string, value: string) -> bool",
		Parameters: []ParamDef{{Name: "pattern", Doc: "Regex pattern"}, {Name: "value", Doc: "String to match"}},
	},
	{
		Name: "regexp_replace", Kind: KindFunction,
		Brief: "Regex replacement", Doc: "Replace matches of a regex pattern",
		Signature:  "regexp_replace(value: string, pattern: string, replacement: string) -> string",
		Parameters: []ParamDef{{Name: "value", Doc: "Input string"}, {Name: "pattern", Doc: "Regex pattern"}, {Name: "replacement", Doc: "Replacement string"}},
	},
	{
		Name: "replace", Kind: KindFunction,
		Brief: "String replacement", Doc: "Replace occurrences of a substring",
		Signature:  "replace(value: string, old: string, new: string) -> string",
		Parameters: []ParamDef{{Name: "value", Doc: "Input string"}, {Name: "old", Doc: "String to replace"}, {Name: "new", Doc: "Replacement string"}},
	},
	{
		Name: "round", Kind: KindFunction,
		Brief: "Round a number", Doc: "Round a number to the nearest integer",
		Signature:  "round(value: number) -> number",
		Parameters: []ParamDef{{Name: "value", Doc: "Numeric value"}},
	},
	{
		Name: "split", Kind: KindFunction,
		Brief: "Split string", Doc: "Split a string by a separator",
		Signature:  "split(value: string, sep: string) -> [string]",
		Parameters: []ParamDef{{Name: "value", Doc: "String to split"}, {Name: "sep", Doc: "Separator"}},
	},
	{
		Name: "acos", Kind: KindFunction,
		Brief: "Arccosine", Doc: "Return the arccosine of a number, in radians",
		Signature:  "acos(val: number) -> float64",
		Parameters: []ParamDef{{Name: "val", Doc: "Numeric value"}},
	},
	{
		Name: "asin", Kind: KindFunction,
		Brief: "Arcsine", Doc: "Return the arcsine of a number, in radians",
		Signature:  "asin(val: number) -> float64",
		Parameters: []ParamDef{{Name: "val", Doc: "Numeric value"}},
	},
	{
		Name: "atan", Kind: KindFunction,
		Brief: "Arctangent", Doc: "Return the arctangent of a number, in radians",
		Signature:  "atan(val: number) -> float64",
		Parameters: []ParamDef{{Name: "val", Doc: "Numeric value"}},
	},
	{
		Name: "atan2", Kind: KindFunction,
		Brief: "Angle of a point from the x-axis", Doc: "Return the angle in radians, from -π to π, between the positive x-axis and the point (x, y). Note that y comes first",
		Signature:  "atan2(y: number, x: number) -> float64",
		Parameters: []ParamDef{{Name: "y", Doc: "Y coordinate"}, {Name: "x", Doc: "X coordinate"}},
	},
	{
		Name: "cos", Kind: KindFunction,
		Brief: "Cosine", Doc: "Return the cosine of an angle in radians",
		Signature:  "cos(val: number) -> float64",
		Parameters: []ParamDef{{Name: "val", Doc: "Angle in radians"}},
	},
	{
		Name: "exp", Kind: KindFunction,
		Brief: "Exponential function", Doc: "Return e raised to the power of a number (the inverse of log)",
		Signature:  "exp(val: number) -> float64",
		Parameters: []ParamDef{{Name: "val", Doc: "Exponent"}},
	},
	{
		Name: "pi", Kind: KindFunction,
		Brief: "The constant π", Doc: "Return the constant π as a float64",
		Signature:  "pi() -> float64",
		Parameters: []ParamDef{},
	},
	{
		Name: "sin", Kind: KindFunction,
		Brief: "Sine", Doc: "Return the sine of an angle in radians",
		Signature:  "sin(val: number) -> float64",
		Parameters: []ParamDef{{Name: "val", Doc: "Angle in radians"}},
	},
	{
		Name: "tan", Kind: KindFunction,
		Brief: "Tangent", Doc: "Return the tangent of an angle in radians",
		Signature:  "tan(val: number) -> float64",
		Parameters: []ParamDef{{Name: "val", Doc: "Angle in radians"}},
	},
	{
		Name: "hash", Kind: KindFunction,
		Brief: "Content hash of a value", Doc: "Return a 16-byte hash that identifies a value by its type and content",
		Signature:  "hash(val: any) -> bytes",
		Parameters: []ParamDef{{Name: "val", Doc: "Value to hash"}},
	},
	{
		Name: "get", Kind: KindFunction,
		Brief: "Look up a table row by key", Doc: "Return the row of a table with the given primary key, or none if there is no such row. Requires a database",
		Signature:  "get(table, key: any) -> any",
		Parameters: []ParamDef{{Name: "table", Doc: "Table name, optionally table@branch"}, {Name: "key", Doc: "Primary key of the row"}},
	},
	{
		Name: "deref", Kind: KindFunction,
		Brief: "Row that a ref refers to", Doc: "Return the table row that a ref refers to, or none if there is no such row. Requires a database",
		Signature:  "deref(ref: any) -> any",
		Parameters: []ParamDef{{Name: "ref", Doc: "Ref returned by put()"}},
	},
	{
		Name: "resolve", Kind: KindFunction,
		Brief: "Replace refs with their rows", Doc: "Replace each ref in a value with the table row it refers to. Requires a database",
		Signature:  "resolve(val: any) -> any",
		Parameters: []ParamDef{{Name: "val", Doc: "Value containing refs"}},
	},
	{
		Name: "sqrt", Kind: KindFunction,
		Brief: "Square root", Doc: "Calculate the square root of a number",
		Signature:  "sqrt(value: number) -> float64",
		Parameters: []ParamDef{{Name: "value", Doc: "Numeric value"}},
	},
	{
		Name: "strftime", Kind: KindFunction,
		Brief: "Format time as string", Doc: "Format a timestamp as a string using a format specifier",
		Signature:  "strftime(format: string, time: time) -> string",
		Parameters: []ParamDef{{Name: "format", Doc: "Format string"}, {Name: "time", Doc: "Timestamp value"}},
	},
	{
		Name: "trim", Kind: KindFunction,
		Brief: "Trim whitespace", Doc: "Remove leading and trailing whitespace from a string",
		Signature:  "trim(value: string) -> string",
		Parameters: []ParamDef{{Name: "value", Doc: "String to trim"}},
	},
	{
		Name: "typename", Kind: KindFunction,
		Brief: "Get type name", Doc: "Return the name of a value's type as a string",
		Signature:  "typename(value: any) -> string",
		Parameters: []ParamDef{{Name: "value", Doc: "Value to check"}},
	},
	{
		Name: "typeof", Kind: KindFunction,
		Brief: "Get type of value", Doc: "Return the type of a value",
		Signature:  "typeof(value: any) -> type",
		Parameters: []ParamDef{{Name: "value", Doc: "Value to check"}},
	},
	{
		Name: "under", Kind: KindFunction,
		Brief: "Get underlying value", Doc: "Unwrap a value to get its underlying representation",
		Signature:  "under(value: any) -> any",
		Parameters: []ParamDef{{Name: "value", Doc: "Value to unwrap"}},
	},
	{
		Name: "unflatten", Kind: KindFunction,
		Brief: "Unflatten records", Doc: "Convert dotted field names back into nested records",
		Signature:  "unflatten(record: record) -> record",
		Parameters: []ParamDef{{Name: "record", Doc: "Record to unflatten"}},
	},
	{
		Name: "upper", Kind: KindFunction,
		Brief: "Convert to uppercase", Doc: "Convert a string to uppercase",
		Signature:  "upper(value: string) -> string",
		Parameters: []ParamDef{{Name: "value", Doc: "String to convert"}},
	},

	// Additional functions that need signatures
	{
		Name: "cast", Kind: KindFunction,
		Brief: "Cast value to type", Doc: "Convert a value to a specified type",
		Signature:  "cast(value: any, type: type) -> any",
		Parameters: []ParamDef{{Name: "value", Doc: "Value to cast"}, {Name: "type", Doc: "Target type"}},
	},
	{
		Name: "error", Kind: KindFunction,
		Brief: "Create error value", Doc: "Create an error value with a message",
		Signature:  "error(message: string) -> error",
		Parameters: []ParamDef{{Name: "message", Doc: "Error message"}},
	},

	{
		Name: "array_type", Kind: KindFunction,
		Brief: "Form an array type", Doc: "Form an array type from a type value",
		Signature:  "array_type(t: type) -> type",
		Parameters: []ParamDef{{Name: "t", Doc: "Element type"}},
	},
	{
		Name: "defuse", Kind: KindFunction,
		Brief: "Undo fuse", Doc: "Undo the effects of the fuse operator, restoring each value's original type",
		Signature:  "defuse(val: any) -> any",
		Parameters: []ParamDef{{Name: "val", Doc: "Fused value"}},
	},
	{
		Name: "downcast", Kind: KindFunction,
		Brief: "Convert to a subtype", Doc: "Convert a value to a narrower target type; the inverse of upcast",
		Signature:  "downcast(val: any, target: type) -> any",
		Parameters: []ParamDef{{Name: "val", Doc: "Value to convert"}, {Name: "target", Doc: "Target type"}},
	},
	{
		Name: "enum_type", Kind: KindFunction,
		Brief: "Form an enum type", Doc: "Form an enum type from an array of symbols",
		Signature:  "enum_type(a: [string]) -> type",
		Parameters: []ParamDef{{Name: "a", Doc: "Enum symbols"}},
	},
	{
		Name: "error_type", Kind: KindFunction,
		Brief: "Form an error type", Doc: "Form an error type from a type value",
		Signature:  "error_type(t: type) -> type",
		Parameters: []ParamDef{{Name: "t", Doc: "Wrapped type"}},
	},
	{
		Name: "super_type", Kind: KindFunction,
		Brief: "Form a super type", Doc: "Form a super type from a type value (named fusion_type before SuperDB v0.6.0)",
		Signature:  "super_type(t: type) -> type",
		Parameters: []ParamDef{{Name: "t", Doc: "Type"}},
	},
	{
		Name: "greatest", Kind: KindFunction,
		Brief: "Largest of the arguments", Doc: "Return the largest of its arguments (replaces two-argument max)",
		Signature:  "greatest(value: any, ...) -> any",
		Parameters: []ParamDef{{Name: "value", Doc: "Values to compare"}},
	},
	{
		Name: "is_ok", Kind: KindFunction,
		Brief: "Test validity of a value", Doc: "Return true unless the value is an error or none",
		Signature:  "is_ok(val: any) -> bool",
		Parameters: []ParamDef{{Name: "val", Doc: "Value to test"}},
	},
	{
		Name: "json_stringify", Kind: KindFunction,
		Brief: "Format as JSON text", Doc: "Format a value as JSON text",
		Signature:  "json_stringify(val: any) -> string",
		Parameters: []ParamDef{{Name: "val", Doc: "Value to format"}},
	},
	{
		Name: "keys", Kind: KindFunction,
		Brief: "Field names or map keys", Doc: "Return the top-level field names of a record (or record type) or the keys of a map",
		Signature:  "keys(val: record|map|type) -> [any]",
		Parameters: []ParamDef{{Name: "val", Doc: "Record, map, or record type"}},
	},
	{
		Name: "least", Kind: KindFunction,
		Brief: "Smallest of the arguments", Doc: "Return the smallest of its arguments (replaces two-argument min)",
		Signature:  "least(value: any, ...) -> any",
		Parameters: []ParamDef{{Name: "value", Doc: "Values to compare"}},
	},
	{
		Name: "map_type", Kind: KindFunction,
		Brief: "Form a map type", Doc: "Form a map type from key and value types",
		Signature:  "map_type(r: {key: type, value: type}) -> type",
		Parameters: []ParamDef{{Name: "r", Doc: "Record of key and value types"}},
	},
	{
		Name: "named_type", Kind: KindFunction,
		Brief: "Form a named type", Doc: "Form a named type from a name and a type",
		Signature:  "named_type(name: string, t: type) -> type",
		Parameters: []ParamDef{{Name: "name", Doc: "Type name"}, {Name: "t", Doc: "Underlying type"}},
	},
	{
		Name: "ok", Kind: KindFunction,
		Brief: "Convert errors to none", Doc: "Return the value, or none if it is an error (e.g. ok(x) ?? default)",
		Signature:  "ok(val: any) -> any",
		Parameters: []ParamDef{{Name: "val", Doc: "Value"}},
	},
	{
		Name: "option_type", Kind: KindFunction,
		Brief: "Form an option type", Doc: "Form an option type from a type value",
		Signature:  "option_type(t: type) -> type",
		Parameters: []ParamDef{{Name: "t", Doc: "Payload type"}},
	},
	{
		Name: "optionize", Kind: KindFunction,
		Brief: "Unions with missing to option types", Doc: "Convert unions with missing in a type to option types",
		Signature:  "optionize(t: type) -> type",
		Parameters: []ParamDef{{Name: "t", Doc: "Type to convert"}},
	},
	{
		Name: "paths", Kind: KindFunction,
		Brief: "Paths of the leaves of a value", Doc: "Return the paths of the leaves of a value, descending into arrays and maps (replaces fields)",
		Signature:  "paths(val: any) -> [[any]]",
		Parameters: []ParamDef{{Name: "val", Doc: "Value"}},
	},
	{
		Name: "record_type", Kind: KindFunction,
		Brief: "Form a record type", Doc: "Form a record type from a record of types",
		Signature:  "record_type(r: record) -> type",
		Parameters: []ParamDef{{Name: "r", Doc: "Record of field types"}},
	},
	{
		Name: "set_type", Kind: KindFunction,
		Brief: "Form a set type", Doc: "Form a set type from a type value",
		Signature:  "set_type(t: type) -> type",
		Parameters: []ParamDef{{Name: "t", Doc: "Element type"}},
	},
	{
		Name: "some", Kind: KindFunction,
		Brief: "Wrap in an option", Doc: "Wrap a value as the some value of an option type",
		Signature:  "some(val: any) -> any",
		Parameters: []ParamDef{{Name: "val", Doc: "Payload value"}},
	},
	{
		Name: "sum_type", Kind: KindFunction,
		Brief: "Form a union of named types", Doc: "Form a union of named types from a map of names to types",
		Signature:  "sum_type(m: map{string:type}) -> type",
		Parameters: []ParamDef{{Name: "m", Doc: "Map of type names to types"}},
	},
	{
		Name: "superdefuse", Kind: KindFunction,
		Brief: "Undo complete fusion", Doc: "Undo the effects of complete fusion (superfuse)",
		Signature:  "superdefuse(val: any) -> any",
		Parameters: []ParamDef{{Name: "val", Doc: "Fused value"}},
	},
	{
		Name: "supertypeof", Kind: KindFunction,
		Brief: "Type including super types", Doc: "Return the type of a value including its super types, which typeof leaves out",
		Signature:  "supertypeof(val: any) -> type",
		Parameters: []ParamDef{{Name: "val", Doc: "Value"}},
	},
	{
		Name: "union_type", Kind: KindFunction,
		Brief: "Form a union type", Doc: "Form a union type from an array of types",
		Signature:  "union_type(a: [type]) -> type",
		Parameters: []ParamDef{{Name: "a", Doc: "Member types"}},
	},
	{
		Name: "unwrap", Kind: KindFunction,
		Brief: "Payload of an option", Doc: "Return the payload of an option's some value",
		Signature:  "unwrap(val: any) -> any",
		Parameters: []ParamDef{{Name: "val", Doc: "Option value"}},
	},
	{
		Name: "upcast", Kind: KindFunction,
		Brief: "Convert to a supertype", Doc: "Convert a value to a supertype",
		Signature:  "upcast(val: any, target: type) -> any",
		Parameters: []ParamDef{{Name: "val", Doc: "Value to convert"}, {Name: "target", Doc: "Target type"}},
	},
	{
		Name: "uuid", Kind: KindFunction,
		Brief: "Generate a UUID", Doc: "Generate a new UUIDv7 (replaces ksuid)",
		Signature:  "uuid() -> uuid",
		Parameters: []ParamDef{},
	},

	// =========================================================================
	// AGGREGATES
	// =========================================================================

	{
		Name: "count", Kind: KindAggregate,
		Brief: "Count records", Doc: "Count the number of records in a group",
		Signature:  "count() -> int64",
		Parameters: []ParamDef{},
	},
	{
		Name: "sum", Kind: KindAggregate,
		Brief: "Sum of values", Doc: "Calculate the sum of numeric values",
		Signature:  "sum(value: number) -> number",
		Parameters: []ParamDef{{Name: "value", Doc: "Numeric values"}},
	},
	{
		Name: "avg", Kind: KindAggregate,
		Brief: "Average of values", Doc: "Calculate the average of numeric values",
		Signature:  "avg(value: number) -> float64",
		Parameters: []ParamDef{{Name: "value", Doc: "Numeric values"}},
	},
	{
		Name: "collect", Kind: KindAggregate,
		Brief: "Collect values into array", Doc: "Collect all values into an array",
		Signature:  "collect(value: any) -> [any]",
		Parameters: []ParamDef{{Name: "value", Doc: "Values to collect"}},
	},
	{
		Name: "collect_map", Kind: KindAggregate,
		Brief: "Collect into map", Doc: "Collect key-value pairs into a map",
		Signature:  "collect_map(key: any, value: any) -> map",
		Parameters: []ParamDef{{Name: "key", Doc: "Map keys"}, {Name: "value", Doc: "Map values"}},
	},
	{
		Name: "dcount", Kind: KindAggregate,
		Brief: "Distinct count", Doc: "Count the number of distinct values",
		Signature:  "dcount(value: any) -> int64",
		Parameters: []ParamDef{{Name: "value", Doc: "Values to count"}},
	},
	{
		Name: "any", Kind: KindAggregate,
		Brief: "Any value from group", Doc: "Return any arbitrary value from a group",
		Signature:  "any(value: any) -> any",
		Parameters: []ParamDef{{Name: "value", Doc: "Values to choose from"}},
	},
	{
		Name: "union", Kind: KindAggregate,
		Brief: "Union of values", Doc: "Create a set union of all values",
		Signature:  "union(value: any) -> set",
		Parameters: []ParamDef{{Name: "value", Doc: "Values to union"}},
	},
	{
		Name: "fuse", Kind: KindAggregate,
		Brief: "Fuse schemas in group", Doc: "Fuse schemas together within a group",
		Signature:  "fuse(value: any) -> type",
		Parameters: []ParamDef{{Name: "value", Doc: "Values to fuse"}},
	},
	{
		Name: "and", Kind: KindAggregate,
		Brief: "Logical AND aggregate", Doc: "Returns true if all values in the group are true",
		Signature:  "and(value: bool) -> bool",
		Parameters: []ParamDef{{Name: "value", Doc: "Boolean values"}},
	},
	{
		Name: "or", Kind: KindAggregate,
		Brief: "Logical OR aggregate", Doc: "Returns true if any value in the group is true",
		Signature:  "or(value: bool) -> bool",
		Parameters: []ParamDef{{Name: "value", Doc: "Boolean values"}},
	},
	{
		Name: "array_agg", Kind: KindAggregate,
		Brief: "Aggregate values into an array", Doc: "Aggregate input values into an array; null when there are none",
		Signature:  "array_agg(value: any) -> [any]",
		Parameters: []ParamDef{{Name: "value", Doc: "Values to collect"}},
	},
	{
		Name: "median", Kind: KindAggregate,
		Brief: "Median value", Doc: "Calculate the exact median of numeric values, averaging the two middle values when the count is even",
		Signature:  "median(value: number) -> float64",
		Parameters: []ParamDef{{Name: "value", Doc: "Numeric values"}},
	},
	{
		Name: "quantile", Kind: KindAggregate,
		Brief: "Quantile (percentile) value", Doc: "Calculate the exact q-quantile of numeric values, interpolating between the two nearest",
		Signature:  "quantile(value: number, q: float64) -> float64",
		Parameters: []ParamDef{{Name: "value", Doc: "Numeric values"}, {Name: "q", Doc: "Constant from 0 to 1, e.g. 0.95 for the 95th percentile"}},
	},
	{
		Name: "max", Kind: KindAggregate,
		Brief: "Maximum value", Doc: "Return the maximum of the input values",
		Signature:  "max(value: number|string) -> number|string",
		Parameters: []ParamDef{{Name: "value", Doc: "Values to compare"}},
	},
	{
		Name: "min", Kind: KindAggregate,
		Brief: "Minimum value", Doc: "Return the minimum of the input values",
		Signature:  "min(value: number|string) -> number|string",
		Parameters: []ParamDef{{Name: "value", Doc: "Values to compare"}},
	},
	{
		Name: "superfuse", Kind: KindAggregate,
		Brief: "Complete fused type", Doc: "Compute a complete fused type of the input values",
		Signature:  "superfuse(value: any) -> type",
		Parameters: []ParamDef{{Name: "value", Doc: "Values to fuse"}},
	},
}
