package fluidtwophase

import (
	"fmt"
	"os"
	"path/filepath"
	"reflect"
	"regexp"
	"runtime"
	"strings"
	"testing"
)

func readGoDocFile(t *testing.T, path string) string {
	t.Helper()
	data, err := os.ReadFile(filepath.Clean(path))
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

type docExample struct{ code, output string }

func markedDocExamples(t *testing.T, source string) []docExample {
	t.Helper()
	pattern := regexp.MustCompile(`(?m)^\t// docs:start\n((?:[^\n]*\n)*?)\t// docs:end\n\n\t// Output:\n((?:\t// [^\n]*\n)+)}`)
	matches := pattern.FindAllStringSubmatch(source, -1)
	if len(matches) != 2 {
		t.Fatalf("example_test.go: got %d complete marked examples, want 2", len(matches))
	}
	examples := make([]docExample, 0, len(matches))
	for _, match := range matches {
		code := strings.TrimPrefix(strings.ReplaceAll(strings.TrimSuffix(match[1], "\n"), "\n\t", "\n"), "\t")
		output := strings.TrimPrefix(strings.ReplaceAll(strings.TrimSuffix(match[2], "\n"), "\n\t// ", "\n"), "\t// ")
		examples = append(examples, docExample{code, output})
	}
	return examples
}

func docOutputDifference(doc, want string) string {
	const marker = "<!-- expected output of go/example_test.go -->\n```text\n"
	_, tail, found := strings.Cut(doc, marker)
	if !found {
		return "docs/go.md: missing expected-output marker and text block"
	}
	got, _, closed := strings.Cut(tail, "\n```")
	if !closed {
		return "docs/go.md: unclosed expected-output text block"
	}
	start := strings.Index(doc, marker) + len(marker)
	firstLine := strings.Count(doc[:start], "\n") + 1
	actual, expected := strings.Split(got, "\n"), strings.Split(want, "\n")
	for i := 0; i < max(len(actual), len(expected)); i++ {
		if i >= len(actual) || i >= len(expected) {
			return fmt.Sprintf("docs/go.md:%d: output line count differs: got %d, want %d", firstLine+i, len(actual), len(expected))
		}
		if actual[i] != expected[i] {
			return fmt.Sprintf("docs/go.md:%d: got %q, want %q", firstLine+i, actual[i], expected[i])
		}
	}
	return ""
}

func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := readGoDocFile(t, "../docs/go.md")
	examples := markedDocExamples(t, readGoDocFile(t, "example_test.go"))
	outputs := make([]string, 0, len(examples))
	for i, example := range examples {
		if !strings.Contains(doc, "```go\n"+example.code+"\n```") {
			t.Errorf("docs/go.md: marked example %d differs from example_test.go", i+1)
		}
		outputs = append(outputs, example.output)
	}
	if difference := docOutputDifference(doc, strings.Join(outputs, "\n")); difference != "" {
		t.Error(difference)
	}
}

func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := readGoDocFile(t, "../docs/go.md")
	for rustName, function := range rustGoVoidPorts() {
		name := runtime.FuncForPC(reflect.ValueOf(function).Pointer()).Name()
		name, _, _ = strings.Cut(name, "[")
		name = name[strings.LastIndex(name, ".")+1:]
		if !strings.Contains(doc, "`"+name+"`") {
			t.Errorf("docs/go.md: missing Go function %s (Rust %s)", name, rustName)
		}
	}
}
