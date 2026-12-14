package fluidtwophase

import (
	"errors"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"
)

// repoRoot finds the module from either its root or a child package.
func repoRoot(t *testing.T) string {
	t.Helper()
	dir, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	for {
		if _, err := os.Stat(filepath.Join(dir, "go.mod")); err == nil {
			return filepath.Dir(dir)
		} else if !errors.Is(err, fs.ErrNotExist) {
			t.Fatal(err)
		}
		parent := filepath.Dir(dir)
		if parent == dir {
			t.Fatal("go.mod: module root not found")
		}
		dir = parent
	}
}

func repoMissing(t *testing.T, rel string, err error) {
	t.Helper()
	if !errors.Is(err, fs.ErrNotExist) || os.Getenv("RICEMATH_REPO_TESTS") == "1" {
		t.Fatalf("%s: %v", rel, err)
	}
	t.Skipf("%s: not in a clone of the repository", rel)
}

func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	data, err := os.ReadFile(filepath.Join(repoRoot(t), filepath.FromSlash(rel)))
	if err != nil {
		repoMissing(t, rel, err)
	}
	return data
}

func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	dir := filepath.Join(repoRoot(t), filepath.FromSlash(rel))
	info, err := os.Stat(dir)
	if err != nil {
		repoMissing(t, rel, err)
	}
	if !info.IsDir() {
		t.Fatalf("%s: not a directory", rel)
	}
	return os.DirFS(dir)
}

// Given absent repository inputs, the helpers skip in a module copy and fail in a clone.
func TestRepositoryInputsMissing(t *testing.T) {
	if kind := os.Getenv("RICEMATH_REPO_PROBE"); kind != "" {
		t.Chdir(t.TempDir())
		if err := os.WriteFile("go.mod", []byte("module probe\n"), 0o600); err != nil {
			t.Fatal(err)
		}
		if kind == "file" {
			repoFile(t, "absent-repository-file")
		} else {
			repoDir(t, "absent-repository-file")
		}
		t.Fatal("missing input accepted")
	}
	for _, kind := range []string{"file", "directory"} {
		for _, strict := range []string{"0", "1"} {
			t.Run(kind+strict, func(t *testing.T) {
				executable, err := os.Executable()
				if err != nil {
					t.Fatal(err)
				}
				//nolint:gosec // The executable is this test binary, returned by os.Executable.
				cmd := exec.Command(executable, "-test.run=^TestRepositoryInputsMissing$", "-test.v")
				cmd.Env = append(os.Environ(), "RICEMATH_REPO_PROBE="+kind, "RICEMATH_REPO_TESTS="+strict)
				out, err := cmd.CombinedOutput()
				if strict == "1" {
					if err == nil || !strings.Contains(string(out), "absent-repository-file:") {
						t.Fatalf("expected named failure: %v\n%s", err, out)
					}
				} else if err != nil || !strings.Contains(string(out), "--- SKIP:") || !strings.Contains(string(out), "absent-repository-file: not in a clone of the repository") {
					t.Fatalf("expected named skip: %v\n%s", err, out)
				}
			})
		}
	}
}

// Given fixture copies, the gate accepts equal bytes and rejects differences with both paths.
func TestGateFixtureCopies(t *testing.T) {
	gate := string(repoFile(t, "tools/gate.sh"))
	_, check, found := strings.Cut(gate, "for copy in go/testdata/fixtures/*; do\n")
	if !found {
		t.Fatal("fixture copy check missing")
	}
	check, _, found = strings.Cut(check, "\ndone\n")
	if !found {
		t.Fatal("fixture copy check incomplete")
	}
	dir := t.TempDir()
	original, copied := "tests/fixtures/probe.tsv", "go/testdata/fixtures/probe.tsv"
	for _, name := range []string{original, copied} {
		if err := os.MkdirAll(filepath.Join(dir, filepath.Dir(name)), 0o700); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(filepath.Join(dir, name), []byte("probe\n"), 0o600); err != nil {
			t.Fatal(err)
		}
	}
	for _, mismatch := range []bool{false, true} {
		if mismatch {
			if err := os.WriteFile(filepath.Join(dir, copied), []byte("changed\n"), 0o600); err != nil {
				t.Fatal(err)
			}
		}
		cmd := exec.Command("bash")
		cmd.Stdin = strings.NewReader("fail() { echo \"$*\"; exit 1; }; copy=" + copied + "\n" + check)
		cmd.Dir = dir
		out, err := cmd.CombinedOutput()
		if mismatch {
			if err == nil || !strings.Contains(string(out), original) || !strings.Contains(string(out), copied) {
				t.Fatalf("expected both fixture paths: %v\n%s", err, out)
			}
		} else if err != nil {
			t.Fatalf("equal copies rejected: %v\n%s", err, out)
		}
	}
}
