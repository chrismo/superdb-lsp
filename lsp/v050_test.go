package main

import "testing"

func TestV050FunctionsRegistered(t *testing.T) {
	funcs := []string{
		"greatest", "least", "uuid", "ok", "is_ok", "keys", "paths",
		"defuse", "superdefuse", "optionize", "supertypeof", "upcast", "downcast",
		"named_type", "sum_type", "json_stringify", "some", "unwrap",
		"array_type", "set_type", "error_type", "fusion_type", "option_type",
		"record_type", "map_type", "union_type", "enum_type",
	}
	for _, name := range funcs {
		b := Builtins.Lookup(name)
		if b == nil || b.Kind != KindFunction {
			t.Errorf("%s: want a function, got %+v", name, b)
		}
	}
	for _, name := range []string{"array_agg", "superfuse", "max", "min"} {
		b := Builtins.Lookup(name)
		if b == nil || b.Kind != KindAggregate {
			t.Errorf("%s: want an aggregate, got %+v", name, b)
		}
	}
}

func TestV050RemovedBuiltinsGone(t *testing.T) {
	for _, name := range []string{"quiet", "fields", "ksuid", "missing", "first", "last"} {
		if b := Builtins.Lookup(name); b != nil && (b.Kind == KindFunction || b.Kind == KindAggregate) {
			t.Errorf("%s: still registered as %v", name, b.Kind)
		}
	}
}

func TestV050Signatures(t *testing.T) {
	tests := map[string]int{"round": 1, "log": 1, "compare": 3, "grok": 3}
	for name, want := range tests {
		b := Builtins.Lookup(name)
		if b == nil {
			t.Fatalf("%s not registered", name)
		}
		if got := len(b.Parameters); got != want {
			t.Errorf("%s: %d parameters, want %d (%s)", name, got, want, b.Signature)
		}
	}
}

func TestV050MigrationFixes(t *testing.T) {
	tests := []struct {
		query    string
		wantCode string
		wantFix  string
	}{
		{`values has(a)`, "deprecated-has", "is_ok(a)"},
		{`values quiet(a)`, "deprecated-quiet", "ok("},
		{`where missing(a)`, "deprecated-missing", "not is_ok("},
		{`values fields(this)`, "deprecated-fields", "paths("},
		{`values unblend(this)`, "deprecated-unblend", "defuse("},
		{`values max(a, b)`, "deprecated-max-two-arg", "greatest(a,"},
		{`values min(a,b)`, "deprecated-min-two-arg", "least(a,"},
		{`unnest {id,a}`, "removed-unnest-record", "unnest a with id"},
		{`values x::time`, "deprecated-time-type", "::timestamp"},
		{`where is(x, <time>)`, "deprecated-time-type", "<timestamp>"},
	}
	for _, tt := range tests {
		t.Run(tt.query, func(t *testing.T) {
			diags := getMigrationDiagnostics(tt.query)
			if len(diags) == 0 {
				t.Fatalf("no migration diagnostic for %s", tt.query)
			}
			d := diags[0]
			if d.Diagnostic.Code != tt.wantCode {
				t.Errorf("code %q, want %q", d.Diagnostic.Code, tt.wantCode)
			}
			if d.Fix == nil {
				t.Fatalf("no fix for %s", tt.query)
			}
			if d.Fix.NewText != tt.wantFix {
				t.Errorf("fix %q, want %q", d.Fix.NewText, tt.wantFix)
			}
		})
	}
}

func TestV050RemovedKsuid(t *testing.T) {
	diags := getMigrationDiagnostics(`values ksuid()`)
	if len(diags) == 0 || diags[0].Diagnostic.Code != "removed-ksuid" {
		t.Fatalf("want removed-ksuid, got %+v", diags)
	}
	if diags[0].Fix != nil {
		t.Errorf("ksuid has no drop-in replacement, got fix %q", diags[0].Fix.NewText)
	}
}

func TestV050MigrationNoFalsePositives(t *testing.T) {
	for _, query := range []string{
		`values has(this, "a")`,
		`values is_ok(a), ok(a)`,
		`values paths(this), keys(this)`,
		`summarize max(x), min(y)`,
		`summarize max(f(a, b))`,
		`values greatest(a, b)`,
		`unnest a with id`,
		`values x::timestamp`,
		`where is(x, <timestamp>)`,
		`values {missing_count: 1}`,
	} {
		t.Run(query, func(t *testing.T) {
			if diags := getMigrationDiagnostics(query); len(diags) > 0 {
				t.Errorf("unexpected %s: %s", diags[0].Diagnostic.Code, diags[0].Diagnostic.Message)
			}
		})
	}
}

func TestV050SyntaxParses(t *testing.T) {
	for _, query := range []string{
		`values x.(int64) ?? 0`,
		`values match this when int64 "int" when string "str" else "other"`,
		`unnest a with id`,
		`unnest item:=a with id`,
		`with t as materialized (select 1 as x) select * from t`,
		`let q = materialized (values 1) values q`,
		`values has(this, "a")`,
	} {
		t.Run(query, func(t *testing.T) {
			if diags := parseAndGetDiagnostics(query); len(diags) > 0 {
				t.Errorf("unexpected diagnostic: %s", diags[0].Message)
			}
		})
	}
}
