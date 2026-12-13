package fluidtwophase

import (
	"fmt"
	"os"
	"os/exec"
	"path/filepath"
	"reflect"
	"regexp"
	"runtime"
	"strings"
	"testing"
)

type readmeExample struct{ code, want string }

// readmeExamples returns each go block of go/README.md that a text block follows.
func readmeExamples(t *testing.T) []readmeExample {
	t.Helper()
	doc := readGoDocFile(t, "README.md")
	fence := regexp.MustCompile("(?s)```(\\w+)\n(.*?)\n```")
	blocks := fence.FindAllStringSubmatchIndex(doc, -1)
	var out []readmeExample
	for i := 0; i+1 < len(blocks); i++ {
		first, second := blocks[i], blocks[i+1]
		if doc[first[2]:first[3]] != "go" || doc[second[2]:second[3]] != "text" || doc[first[1]:second[0]] != "\n\n" {
			continue
		}
		out = append(out, readmeExample{doc[first[4]:first[5]], doc[second[4]:second[5]]})
	}
	return out
}

func runGoProgram(t *testing.T, source string) string {
	t.Helper()
	abs, err := filepath.Abs(".")
	if err != nil {
		t.Fatal(err)
	}
	dir := t.TempDir()
	gomod := "module ex\n\ngo 1.24\n\nrequire github.com/ricemath/ricemath-fluid-twophase-rust/go v0.0.0\n" +
		"replace github.com/ricemath/ricemath-fluid-twophase-rust/go => " + abs + "\n"
	for name, content := range map[string]string{"go.mod": gomod, "main.go": source} {
		if err := os.WriteFile(filepath.Join(dir, name), []byte(content), 0o600); err != nil {
			t.Fatal(err)
		}
	}
	cmd := exec.Command("go", "run", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOTOOLCHAIN=local", "GOPROXY=off", "GOWORK=off", "GOFLAGS=-mod=mod", "CGO_ENABLED=0")
	out, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s", err, out)
	}
	return strings.TrimRight(string(out), "\n")
}

// TestReadmeExamplesRun runs each example of go/README.md and compares its output with the text block after it.
func TestReadmeExamplesRun(t *testing.T) {
	examples := readmeExamples(t)
	if len(examples) < 50 {
		t.Fatalf("go/README.md: got %d examples, want at least 50", len(examples))
	}
	var body strings.Builder
	var wants []string
	for _, example := range examples {
		if strings.HasPrefix(example.code, "package main") {
			if got := runGoProgram(t, example.code+"\n"); got != example.want {
				t.Errorf("go/README.md: program output %q, want %q", got, example.want)
			}
			continue
		}
		fmt.Fprintf(&body, "func ex%d() {\n\t%s\n}\n\n", len(wants), strings.ReplaceAll(example.code, "\n", "\n\t"))
		wants = append(wants, example.want)
	}
	var program strings.Builder
	program.WriteString("package main\n\nimport (\n\t\"errors\"\n\t\"fmt\"\n\n\tfluidtwophase \"github.com/ricemath/ricemath-fluid-twophase-rust/go\"\n)\n\n")
	program.WriteString("var _ = errors.Is\n\n" + body.String() + "func main() {\n")
	for i := range wants {
		fmt.Fprintf(&program, "\tfmt.Println(\"@@%d\")\n\tex%d()\n", i, i)
	}
	program.WriteString("}\n")
	got := strings.Split(runGoProgram(t, program.String()), "@@")[1:]
	if len(got) != len(wants) {
		t.Fatalf("got %d outputs, want %d", len(got), len(wants))
	}
	for i, want := range wants {
		_, output, _ := strings.Cut(got[i], "\n")
		if strings.TrimRight(output, "\n") != want {
			t.Errorf("go/README.md: example %d output %q, want %q", i, output, want)
		}
	}
}

// TestReadmeNamesEveryFunction checks that go/README.md has a section for each void-fraction port.
func TestReadmeNamesEveryFunction(t *testing.T) {
	doc := readGoDocFile(t, "README.md")
	for rustName, function := range rustGoVoidPorts() {
		name := runtime.FuncForPC(reflect.ValueOf(function).Pointer()).Name()
		name, _, _ = strings.Cut(name, "[")
		name = name[strings.LastIndex(name, ".")+1:]
		if !strings.Contains(doc, "### `"+name+"`") {
			t.Errorf("go/README.md: missing section for %s (Rust %s)", name, rustName)
		}
	}
}
