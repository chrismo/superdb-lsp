package main

import (
	"errors"
	"strings"

	"github.com/brimdata/super"
	"github.com/brimdata/super/scode"
	"github.com/brimdata/super/sup"
)

// formatDataDocument formats a SUP data file
func formatDataDocument(text string, options FormattingOptions) string {
	// The formatter works from parsed values, which don't include comments.
	if hasDataComment(text) {
		return text
	}

	// Parse the data values
	values, err := parseDataValuesForFormat(text)
	if err != nil {
		// If parsing fails, return the original text
		return text
	}

	if len(values) == 0 {
		return text
	}

	// Determine indentation
	indentSize := 0
	if options.InsertSpaces {
		indentSize = options.TabSize
	} else {
		indentSize = 4 // Use 4-space equivalent for tabs
	}

	// Format each value with the sup.Formatter
	formatter := sup.NewFormatter(indentSize, true, nil)

	var result strings.Builder
	for i, val := range values {
		if i > 0 {
			result.WriteString("\n")
		}
		formatted := formatter.FormatValue(*val)
		result.WriteString(formatted)
	}

	formatted := result.String()

	// Handle trailing whitespace
	if options.TrimTrailingWhitespace {
		lines := strings.Split(formatted, "\n")
		for i, line := range lines {
			lines[i] = strings.TrimRight(line, " \t")
		}
		formatted = strings.Join(lines, "\n")
	}

	// Handle final newlines
	if options.TrimFinalNewlines {
		formatted = strings.TrimRight(formatted, "\n")
	}
	if options.InsertFinalNewline && !strings.HasSuffix(formatted, "\n") {
		formatted += "\n"
	}

	return formatted
}

// The parser reports a value cut off by the end of the file as a normal end of
// input. A marker value after the text comes back intact only if nothing was cut off.
const endMarker = "superdb-lsp end marker"

func parseDataValuesForFormat(text string) ([]*super.Value, error) {
	var values []*super.Value

	parser := sup.NewParser(strings.NewReader(text + "\n\"" + endMarker + "\""))
	sctx := super.NewContext()
	analyzer := sup.NewAnalyzer()

	for {
		ast, err := parser.ParseValue()
		if err != nil {
			return nil, err
		}
		if ast == nil {
			break
		}
		val, err := analyzer.ConvertValue(sctx, ast)
		if err != nil {
			return nil, err
		}
		// The value points into its builder's buffer, so builders can't be shared.
		superVal, err := sup.Build(scode.NewBuilder(), val)
		if err != nil {
			return nil, err
		}
		values = append(values, &superVal)
	}

	last := len(values) - 1
	if last < 0 || values[last].Type() != super.TypeString || values[last].AsString() != endMarker {
		return nil, errors.New("unfinished value at end of file")
	}
	return values[:last], nil
}

func hasDataComment(text string) bool {
	inString := false
	for i := 0; i < len(text); i++ {
		switch c := text[i]; {
		case inString && c == '\\':
			i++
		case c == '"':
			inString = !inString
		case !inString && (strings.HasPrefix(text[i:], "//") || strings.HasPrefix(text[i:], "/*")):
			return true
		}
	}
	return false
}

// isDataFile checks if a URI represents a .sup data file
func isDataFile(uri string) bool {
	return strings.HasSuffix(strings.ToLower(uri), ".sup")
}
