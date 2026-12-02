package fluidtwophase

import (
	"errors"
	"fmt"
	"math"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-fluid-twophase-rust/go/internal/fixture"
)

func TestVersionAndModule(t *testing.T) {
	cargo, err := os.ReadFile("../Cargo.toml")
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(string(cargo), "\nversion = \""+Version+"\"\n") {
		t.Fatal("version differs from Cargo.toml")
	}
	module, err := os.ReadFile("go.mod")
	if err != nil {
		t.Fatal(err)
	}
	if string(module) != "module github.com/ricemath/ricemath-fluid-twophase-rust/go\n\ngo 1.24\n" {
		t.Fatal("unexpected module declaration")
	}
	if _, err := os.Stat("go.sum"); !errors.Is(err, os.ErrNotExist) {
		t.Fatalf("go.sum: %v", err)
	}
}

func TestErrors(t *testing.T) {
	invalid := &InvalidInputError{Name: "x", Reason: "must be finite"}
	missing := &NoValueError{Reason: "the result is not a finite value of the type"}
	for _, tc := range []struct {
		value, own, other error
		text              string
	}{
		{invalid, ErrInvalidInput, ErrNoValue, "invalid input x: must be finite"},
		{missing, ErrNoValue, ErrInvalidInput, "no value: the result is not a finite value of the type"},
	} {
		wrapped := fmt.Errorf("wrapped: %w", tc.value)
		if tc.value.Error() != tc.text || !errors.Is(wrapped, tc.own) || errors.Is(wrapped, tc.other) {
			t.Fatalf("error contract: %v", wrapped)
		}
	}
	var input *InvalidInputError
	if !errors.As(fmt.Errorf("wrapped: %w", invalid), &input) || *input != *invalid {
		t.Fatal("InvalidInputError fields lost")
	}
	var noValue *NoValueError
	if !errors.As(fmt.Errorf("wrapped: %w", missing), &noValue) || *noValue != *missing {
		t.Fatal("NoValueError fields lost")
	}
}

func TestFixtureTables(t *testing.T) {
	for _, name := range []string{"values.tsv", "values_f32.tsv"} {
		t.Run(name, func(t *testing.T) {
			path := filepath.Join("..", "tests", "fixtures", name)
			table, err := fixture.Read(path)
			if err != nil {
				t.Fatal(err)
			}
			if len(table.Rows) != 3578 {
				t.Fatalf("rows: %d", len(table.Rows))
			}
			data, err := os.ReadFile(path) //nolint:gosec // The path comes only from the two fixed fixture names above.
			if err != nil {
				t.Fatal(err)
			}
			for _, line := range strings.Split(string(data), "\n") {
				if strings.HasPrefix(line, "#") {
					continue
				}
				if !reflect.DeepEqual(table.Columns, strings.Split(line, "\t")) {
					t.Fatal("header differs")
				}
				break
			}
			for index, column := range table.Columns {
				if table.Col(column) != index {
					t.Fatalf("column %s", column)
				}
			}
			if table.Col("absent") != -1 {
				t.Fatal("absent column found")
			}
		})
	}
}

func TestFixtureReadFailures(t *testing.T) {
	path := filepath.Join(t.TempDir(), "table.tsv")
	if _, err := fixture.Read(path); err == nil {
		t.Fatal("missing file accepted")
	}
	for _, data := range []string{"a\tb\n1\n", "a\n1\t2\n", "# comment\n"} {
		if err := os.WriteFile(path, []byte(data), 0o600); err != nil {
			t.Fatal(err)
		}
		if _, err := fixture.Read(path); err == nil {
			t.Fatal("invalid table accepted")
		}
	}
}

func TestFixtureNumbers(t *testing.T) {
	for _, field := range []string{"nan", "inf", "-inf", "1.25"} {
		value, ok, err := fixture.Float(field)
		if err != nil || !ok {
			t.Fatalf("%s: %v", field, err)
		}
		if (field == "nan" && !math.IsNaN(value)) || (field == "inf" && !math.IsInf(value, 1)) || (field == "-inf" && !math.IsInf(value, -1)) || (field == "1.25" && value != 1.25) {
			t.Fatalf("%s: %v", field, value)
		}
	}
	if _, ok, err := fixture.Float("-"); ok || err != nil {
		t.Fatal("missing number")
	}
	if _, _, err := fixture.Float("bad"); err == nil {
		t.Fatal("invalid number accepted")
	}
	values, err := fixture.Floats("1.25,-2", ",")
	if err != nil || !reflect.DeepEqual(values, []float64{1.25, -2}) {
		t.Fatalf("list: %v, %v", values, err)
	}
	if values, err := fixture.Floats("-", " "); err != nil || len(values) != 0 {
		t.Fatal("missing list")
	}
	if _, err := fixture.Floats("bad", " "); err == nil {
		t.Fatal("invalid list accepted")
	}
}
