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
	doc := string(repoFile(t, "docs/go.md"))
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
	doc := string(repoFile(t, "docs/go.md"))
	for rustName, function := range rustGoVoidPorts() {
		name := runtime.FuncForPC(reflect.ValueOf(function).Pointer()).Name()
		name, _, _ = strings.Cut(name, "[")
		name = name[strings.LastIndex(name, ".")+1:]
		if !strings.Contains(doc, "`"+name+"`") {
			t.Errorf("docs/go.md: missing Go function %s (Rust %s)", name, rustName)
		}
	}
}

const goReadmeBadge = "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/fluid-twophase.svg)](https://pkg.go.dev/ricemath.com/fluid-twophase)"

func TestGoReadmeSectionsInOrder(t *testing.T) {
	page := readGoDocFile(t, "README.md")
	if !strings.Contains(page, goReadmeBadge) {
		t.Error("README.md: missing the Go Reference badge")
	}
	position := 0
	for _, heading := range []string{"# fluidtwophase", "## Install", "## Quick start", "## Functions", "## Errors", "## Accuracy", "## Release notes", "## Help"} {
		at := strings.Index(page[position:], "\n"+heading)
		if at < 0 && position == 0 && strings.HasPrefix(page, heading) {
			position = 1
			continue
		}
		if at < 0 {
			t.Errorf("README.md: heading %q missing or out of order", heading)
			continue
		}
		position += at + 1
	}
	for _, text := range []string{"go get ricemath.com/fluid-twophase@latest", "`go/v", "CHANGELOG.md", "https://pkg.go.dev/ricemath.com/fluid-twophase", "LICENSE-MIT", "LICENSE-APACHE", "MIT OR Apache-2.0"} {
		if !strings.Contains(page, text) {
			t.Errorf("README.md: missing %q", text)
		}
	}
}

// goReadmeExampleDifference compares the first marked example with a README page.
// It returns an empty string when a go block holds the code and its text block holds the output.
func goReadmeExampleDifference(page string, example docExample) string {
	pattern := regexp.MustCompile("(?s)(?m:^)```go\n(package main\n.*?)(?m:^)```\n\n```text\n(.*?)(?m:^)```\n")
	for _, match := range pattern.FindAllStringSubmatchIndex(page, -1) {
		program := page[match[2]:match[3]]
		_, inner, found := strings.Cut(program, "func main() {\n")
		if !found {
			continue
		}
		inner = strings.TrimSuffix(strings.TrimSuffix(inner, "\n"), "}")
		if strings.TrimSpace(strings.ReplaceAll(inner, "\n\t", "\n")) != strings.TrimSpace(example.code) {
			continue
		}
		firstLine := strings.Count(page[:match[4]], "\n") + 1
		got := strings.Split(strings.TrimSuffix(page[match[4]:match[5]], "\n"), "\n")
		want := strings.Split(example.output, "\n")
		for i := 0; i < max(len(got), len(want)); i++ {
			if i >= len(got) || i >= len(want) {
				return fmt.Sprintf("README.md:%d: output line count differs: got %d, want %d", firstLine+i, len(got), len(want))
			}
			if got[i] != want[i] {
				return fmt.Sprintf("README.md:%d: got %q, want %q", firstLine+i, got[i], want[i])
			}
		}
		return ""
	}
	return "README.md: no go block holds the first marked example of example_test.go"
}

func TestGoReadmeHoldsTheFirstExample(t *testing.T) {
	examples := markedDocExamples(t, readGoDocFile(t, "example_test.go"))
	if difference := goReadmeExampleDifference(readGoDocFile(t, "README.md"), examples[0]); difference != "" {
		t.Error(difference)
	}
}

func TestGoReadmeOutputDifferenceNamesTheLine(t *testing.T) {
	examples := markedDocExamples(t, readGoDocFile(t, "example_test.go"))
	page := strings.Replace(readGoDocFile(t, "README.md"), "```text\nslip void fraction: 0\n```", "```text\nslip void fraction: 1\n```", 1)
	difference := goReadmeExampleDifference(page, examples[0])
	if !regexp.MustCompile(`^README\.md:\d+: got "slip void fraction: 1", want "slip void fraction: 0"$`).MatchString(difference) {
		t.Errorf("difference does not name the line: %q", difference)
	}
}

func TestGoDocLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, match := range link.FindAllStringSubmatch(readGoDocFile(t, name), -1) {
			target := match[1]
			if strings.HasPrefix(target, "https://") {
				continue
			}
			if strings.Contains(target, "://") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("%s: link %q is not relative to go/ or https", name, target)
				continue
			}
			file, _, _ := strings.Cut(target, "#")
			if _, err := os.Stat(filepath.Clean(file)); err != nil {
				t.Errorf("%s: link %q: %v", name, target, err)
			}
		}
	}
}

func TestGoChangelogTopVersion(t *testing.T) {
	changelog := readGoDocFile(t, "CHANGELOG.md")
	top := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(changelog)
	if len(top) < 2 || top[1] != Version {
		t.Errorf("CHANGELOG.md: top version %v, want %s", top, Version)
	}
	if !strings.Contains(changelog, "go/v"+Version) {
		t.Error("CHANGELOG.md: missing the tag go/v" + Version)
	}
}

func TestGoFilesHaveNoReplaceLine(t *testing.T) {
	entries, err := os.ReadDir(".")
	if err != nil {
		t.Fatal(err)
	}
	replace := regexp.MustCompile(`(?m)^\s*replace\s+ricemath\.com/fluid-twophase`)
	for _, entry := range entries {
		name := entry.Name()
		isDoc := strings.HasSuffix(name, ".md") || (strings.HasSuffix(name, ".go") && !strings.HasSuffix(name, "_test.go"))
		if entry.IsDir() || !isDoc {
			continue
		}
		text := readGoDocFile(t, name)
		if replace.MatchString(text) || strings.Contains(text, "github.com/ricemath/ricemath-fluid-twophase-rust/go") {
			t.Errorf("%s: names a replace line or the old module path", name)
		}
	}
}
