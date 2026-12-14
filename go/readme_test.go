package fluidtwophase

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"runtime"
	"strings"
	"testing"
)

const readmeModule = "github.com/ricemath/ricemath-fluid-twophase-rust/go"

// readmeExample is one code block of go/README.md and the output block after it.
type readmeExample struct{ code, output string }

func unindent(block string) string {
	lines := strings.Split(strings.TrimSuffix(block, "\n"), "\n")
	for i, line := range lines {
		lines[i] = strings.TrimPrefix(line, "  ")
	}
	return strings.Join(lines, "\n")
}

// readmeExamples returns the quick-start programs and the snippets of the function sections.
func readmeExamples(t *testing.T) (programs, snippets []readmeExample) {
	t.Helper()
	page := readGoDocFile(t, "README.md")
	page, _, _ = strings.Cut(page, "\n## Technical notes")
	quick := regexp.MustCompile("(?ms)^```go\n(package main\n.*?)^```\n\n```text\n(.*?)^```\n")
	for _, m := range quick.FindAllStringSubmatch(page, -1) {
		programs = append(programs, readmeExample{strings.TrimSuffix(m[1], "\n"), strings.TrimSuffix(m[2], "\n")})
	}
	sections := regexp.MustCompile("(?ms)^  ```go\n(.*?)^  ```\n\n  ```text\n(.*?)^  ```\n")
	for _, m := range sections.FindAllStringSubmatch(page, -1) {
		snippets = append(snippets, readmeExample{unindent(m[1]), unindent(m[2])})
	}
	return programs, snippets
}

func runReadmeProgram(t *testing.T, source string) string {
	t.Helper()
	goTool := filepath.Join(runtime.GOROOT(), "bin", "go")
	if _, err := os.Stat(goTool); err != nil {
		t.Skip("no go tool available")
	}
	absGo, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	dir := t.TempDir()
	mod := fmt.Sprintf("module example\n\ngo 1.24\n\nrequire %s v0.0.0\n\nreplace %s => %s\n", readmeModule, readmeModule, absGo)
	for name, content := range map[string]string{"go.mod": mod, "main.go": source} {
		if err := os.WriteFile(filepath.Join(dir, name), []byte(content), 0o600); err != nil {
			t.Fatal(err)
		}
	}
	cmd := exec.Command(goTool, "run", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOTOOLCHAIN=local", "GOPROXY=off", "GOWORK=off", "GOFLAGS=-mod=mod")
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s\n%s", err, out, source)
	}
	return strings.TrimSuffix(string(out), "\n")
}

func TestReadmeQuickStartProgramsPrintTheShownOutput(t *testing.T) {
	programs, _ := readmeExamples(t)
	if len(programs) != 2 {
		t.Fatalf("go/README.md: got %d quick-start programs, want 2", len(programs))
	}
	for i, program := range programs {
		if got := runReadmeProgram(t, program.code+"\n"); got != program.output {
			t.Errorf("quick-start program %d: got %q, want %q", i+1, got, program.output)
		}
	}
}

func TestReadmeFunctionExamplesPrintTheShownOutput(t *testing.T) {
	_, snippets := readmeExamples(t)
	if len(snippets) != 48 {
		t.Fatalf("go/README.md: got %d function examples, want 48", len(snippets))
	}
	var source strings.Builder
	source.WriteString("package main\n\nimport (\n\t\"fmt\"\n\n\tfluidtwophase \"" + readmeModule + "\"\n)\n\n")
	for i, snippet := range snippets {
		fmt.Fprintf(&source, "func example%d() {\n\t%s\n}\n\n", i, strings.ReplaceAll(snippet.code, "\n", "\n\t"))
	}
	source.WriteString("func main() {\n")
	for i := range snippets {
		fmt.Fprintf(&source, "\tfmt.Println(\"=== %d\")\n\texample%d()\n", i, i)
	}
	source.WriteString("}\n")
	got := runReadmeProgram(t, source.String())
	pieces := regexp.MustCompile(`(?m)^=== \d+\n`).Split(got, -1)[1:]
	if len(pieces) != len(snippets) {
		t.Fatalf("got %d outputs, want %d", len(pieces), len(snippets))
	}
	for i, piece := range pieces {
		if strings.TrimSuffix(piece, "\n") != snippets[i].output {
			t.Errorf("function example %d: got %q, want %q", i+1, piece, snippets[i].output)
		}
	}
}

func TestReadmeHasASectionForEveryFunction(t *testing.T) {
	page := readGoDocFile(t, "README.md")
	for _, name := range []string{"NewPhases", "SlipVoidFraction", "DriftFluxQuality", "ChisholmBGradient", "BaroczyVoidFraction"} {
		if !strings.Contains(page, "\n### `"+name+"`\n") {
			t.Errorf("go/README.md: no section for %s", name)
		}
	}
	for rustName, function := range rustGoVoidPorts() {
		_ = function
		if !strings.Contains(page, "\n- **In plain words:**") {
			t.Fatalf("go/README.md: no plain-words line for %s", rustName)
		}
	}
	if got := strings.Count(page, "\n### `"); got != 48 {
		t.Errorf("go/README.md: got %d function sections, want 48", got)
	}
}
