package main

import "testing"

func TestV060BuiltinsRegistered(t *testing.T) {
	params := map[string]int{
		"sin": 1, "cos": 1, "tan": 1, "asin": 1, "acos": 1, "atan": 1,
		"atan2": 2, "exp": 1, "pi": 0, "hash": 1, "super_type": 1,
		"get": 2, "deref": 1, "resolve": 1,
	}
	for name, want := range params {
		b := Builtins.Lookup(name)
		if b == nil || b.Kind != KindFunction {
			t.Errorf("%s: want a function, got %+v", name, b)
			continue
		}
		if got := len(b.Parameters); got != want {
			t.Errorf("%s: %d parameters, want %d (%s)", name, got, want, b.Signature)
		}
	}
	for name, want := range map[string]int{"median": 1, "quantile": 2} {
		b := Builtins.Lookup(name)
		if b == nil || b.Kind != KindAggregate {
			t.Errorf("%s: want an aggregate, got %+v", name, b)
			continue
		}
		if got := len(b.Parameters); got != want {
			t.Errorf("%s: %d parameters, want %d (%s)", name, got, want, b.Signature)
		}
	}
}

func TestV060FusionTypeGone(t *testing.T) {
	if b := Builtins.Lookup("fusion_type"); b != nil {
		t.Errorf("fusion_type: still registered as %v", b.Kind)
	}
}

// put() is also an operator, and hover looks names up without context.
func TestV060PutIsStillTheOperator(t *testing.T) {
	if b := Builtins.Lookup("put"); b == nil || b.Kind != KindOperator {
		t.Errorf("put: want the operator, got %+v", b)
	}
}

func TestV060MigrationFixes(t *testing.T) {
	tests := []struct {
		query    string
		wantCode string
		wantFix  string
	}{
		{`values fusion_type(<int64>)`, "deprecated-fusion-type-func", "super_type("},
		{`values x::fusion(int64|string)`, "deprecated-fusion-type", "super("},
		{`values <fusion(all)>`, "deprecated-fusion-type", "super("},
	}
	for _, tt := range tests {
		t.Run(tt.query, func(t *testing.T) {
			diags := getMigrationDiagnostics(tt.query)
			if len(diags) != 1 {
				t.Fatalf("want 1 migration diagnostic, got %+v", diags)
			}
			d := diags[0]
			if d.Diagnostic.Code != tt.wantCode {
				t.Errorf("code %q, want %q", d.Diagnostic.Code, tt.wantCode)
			}
			if d.Fix == nil || d.Fix.NewText != tt.wantFix {
				t.Errorf("fix %+v, want %q", d.Fix, tt.wantFix)
			}
		})
	}
}

func TestV060MigrationNoFalsePositives(t *testing.T) {
	for _, query := range []string{
		`values super_type(<int64>)`,
		`values <super(all)>`,
		`values {fusion: 1}`,
	} {
		t.Run(query, func(t *testing.T) {
			if diags := getMigrationDiagnostics(query); len(diags) > 0 {
				t.Errorf("unexpected %s: %s", diags[0].Diagnostic.Code, diags[0].Diagnostic.Message)
			}
		})
	}
}

func TestV060SyntaxParses(t *testing.T) {
	for _, query := range []string{
		`aggregate avg_size:=sum(size)/count() by k`,
		`median(x), quantile(x, 0.95) by k`,
		`values x::super(int64|string)`,
		`values 1e6`,
		`values get("t", 1)?.name ?? "none"`,
	} {
		t.Run(query, func(t *testing.T) {
			if diags := parseAndGetDiagnostics(query); len(diags) > 0 {
				t.Errorf("unexpected diagnostic: %s", diags[0].Message)
			}
		})
	}
}
