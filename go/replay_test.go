package fluidtwophase

import (
	"errors"
	"fmt"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-fluid-twophase-rust/go/internal/fixture"
)

// num accepts nan, inf, -inf and round-trip decimal text; dash is not a number.
func num(field string) float64 {
	v, ok, err := fixture.Float(field)
	if err != nil || !ok {
		panic(fmt.Sprintf("bad number %q: %v", field, err))
	}
	return v
}

// opt uses dash for an absent number.
func opt(field string) (float64, bool) {
	if field == "-" {
		return 0, false
	}
	return num(field), true
}

// within deliberately rejects NaN, including a NaN bound.
func within(err, bound float64) bool { return err <= bound }
func eps[T Float]() float64          { return float64(epsilon[T]()) }

// finish reports every failed check together, with a stable leading phrase.
func finish(t interface{ Errorf(string, ...any) }, file string, failures []string) {
	checkTest(t, !(len(failures) != 0), "failed rows: %s: %d checks\n%s", file, len(failures), strings.Join(failures, "\n"))
}

// args converts the signature-ordered fields exactly to the fixture type.
func args[T Float](table *fixture.Table, row []string) []T {
	fields := strings.Split(row[table.Col("args")], " ")
	a := make([]T, len(fields))
	for i, field := range fields {
		a[i] = T(num(field))
	}
	return a
}

// phases propagates constructor errors before the function is called.
func phases[T Float](a []T, i int) (Phases[T], error) {
	return NewPhases(a[i], a[i+1], a[i+2], a[i+3])
}

type replayReport struct {
	rows, errorRows, xRows, monoSteps int
	worst                             float64 // Largest route O error in units of eps*scale; bound is k.
}

func isError(want string, err error) bool {
	if name, ok := strings.CutPrefix(want, "InvalidInput:"); ok {
		var input *InvalidInputError
		return errors.Is(err, ErrInvalidInput) && errors.As(err, &input) && input.Name == name
	}
	return want == "NoValue" && errors.Is(err, ErrNoValue)
}

type (
	replayPrevious struct{ y, bound float64 }
	replayState    struct {
		report   replayReport
		failures []string
		last     map[string]replayPrevious
	}
)

// valueRow preserves the Rust route O and X bounds without widening.
// A zero scale requires exact equality. NaN never satisfies a bound.
func valueRow[T Float](s *replayState, table *fixture.Table, row []string, at string, y float64) {
	o := num(row[table.Col("o")])
	unit := eps[T]() * num(row[table.Col("scale")])
	bound := num(row[table.Col("k")]) * unit
	if unit > 0 {
		// Rust f64::max ignores a NaN candidate; it never hides its failure.
		if ratio := math.Abs(y-o) / unit; ratio > s.report.worst {
			s.report.worst = ratio
		}
	}
	if !within(math.Abs(y-o), bound) {
		s.failures = append(s.failures, fmt.Sprintf("%s: route O: got %e, oracle %e, error %e, bound %e", at, y, o, math.Abs(y-o), bound))
	}
	if x, ok := opt(row[table.Col("x")]); ok {
		s.report.xRows++
		if !within(math.Abs(y-x), bound+math.Abs(x-o)) {
			s.failures = append(s.failures, fmt.Sprintf("%s: route X: got %e, route X %e", at, y, x))
		}
	}
	s.monotonic(table, row, at, y, bound)
}

// monotonic groups by the unchanged text after the first argument, in file
// order. The permitted reverse step is twice the larger adjacent row bound.
func (s *replayState) monotonic(table *fixture.Table, row []string, at string, y, bound float64) {
	mono := row[table.Col("mono")]
	if mono != "up" && mono != "down" {
		return
	}
	_, key, _ := strings.Cut(row[table.Col("args")], " ")
	if previous, ok := s.last[key]; ok {
		s.report.monoSteps++
		step := y - previous.y
		if mono == "up" {
			step = previous.y - y
		}
		if !within(step, 2*math.Max(bound, previous.bound)) {
			s.failures = append(s.failures, fmt.Sprintf("%s: route P: not %s: %e then %e", at, mono, previous.y, y))
		}
	}
	s.last[key] = replayPrevious{y, bound}
}

// collectReplay is separate from reporting so guard tests can inspect rejected
// outputs without deliberately failing the enclosing test.
func collectReplay[T Float](t *testing.T, function string, f func([]T) (T, error)) (replayReport, []string) {
	t.Helper()
	file := "values.tsv"
	if is32[T]() {
		file = "values_f32.tsv"
	}
	table, err := fixture.Read("../tests/fixtures/" + file)
	if err != nil {
		t.Fatal(err)
	}
	s := replayState{last: make(map[string]replayPrevious)}
	for _, row := range table.Rows {
		if row[table.Col("function")] != function {
			continue
		}
		s.report.rows++
		a := args[T](table, row)
		at := fmt.Sprintf("%s %s args=%v", file, function, a)
		y, err := f(a)
		want := row[table.Col("error")]
		switch {
		case want != "-":
			s.report.errorRows++
			if !isError(want, err) {
				s.failures = append(s.failures, fmt.Sprintf("%s: expected %s, got %g, %v", at, want, y, err))
			}
		case err != nil:
			s.failures = append(s.failures, fmt.Sprintf("%s: expected a value, got error %v", at, err))
		default:
			valueRow[T](&s, table, row, at, float64(y))
		}
	}
	if s.report.rows == 0 {
		s.failures = append(s.failures, file+": no rows of "+function)
	}
	return s.report, s.failures
}

// replay checks named errors, O: |y-o| <= k*eps*scale,
// X: |y-x| <= k*eps*scale + |x-o|, and the route P monotonic steps.
// Later rows can pass any argument shape through the signature-ordered slice.
func replay[T Float](t *testing.T, function string, f func([]T) (T, error)) replayReport {
	t.Helper()
	report, failures := collectReplay(t, function, f)
	finish(t, function, failures)
	t.Logf("%s: %+v", function, report)
	return report
}

func qualityCall[T Float](f func(T, Phases[T]) (T, error)) func([]T) (T, error) {
	return func(a []T) (T, error) {
		p, err := phases(a, 1)
		if err != nil {
			return 0, err
		}
		return f(a[0], p)
	}
}

// replayQuality adapts a quality followed by phase properties.
func replayQuality[T Float](t *testing.T, name string, f func(T, Phases[T]) (T, error)) replayReport {
	t.Helper()
	return replay(t, name, qualityCall(f))
}

// replaySlip adapts a quality, phase properties, and one trailing scalar.
func replaySlip[T Float](t *testing.T, name string, f func(T, Phases[T], T) (T, error)) replayReport {
	t.Helper()
	return replay(t, name, func(a []T) (T, error) {
		p, err := phases(a, 1)
		if err != nil {
			return 0, err
		}
		return f(a[0], p, a[5])
	})
}

// closeValue is the Rust close property-test bound, relative to b in the type T.
// Its Go name avoids shadowing the built-in channel operation.
func closeValue[T Float](a, b T, k float64) bool {
	return within(math.Abs(float64(a)-float64(b)), k*eps[T]()*math.Abs(float64(b)))
}

// replayErrors captures the single aggregate report for rejection tests.
type replayErrors struct {
	messages []string
}

func (r *replayErrors) Errorf(format string, a ...any) {
	r.messages = append(r.messages, fmt.Sprintf(format, a...))
}

// Given perturbed values or wrong named errors, replay rejects them and emits
// exactly one diagnostic beginning with "failed rows".
func TestReplayGuard(t *testing.T) {
	for _, factor := range []float64{1 + 1e-6, 1 + 0x1p-40} {
		report, failures := collectReplay(t, "slip_void_fraction", func(a []float64) (float64, error) {
			p, err := phases(a, 1)
			if err != nil {
				return 0, err
			}
			y, err := SlipVoidFraction(a[0], p, a[5])
			return y * factor, err
		})
		checkTest(t, !(report.rows != 205 || len(failures) == 0), "perturbation %g accepted: %+v", factor, report)
		captured := &replayErrors{}
		finish(captured, "values.tsv", failures)
		checkTest(t, !(len(captured.messages) != 1 || !strings.HasPrefix(captured.messages[0], "failed rows")), "aggregate message: %v", captured.messages)
	}
	_, missing := collectReplay(t, "missing_function", func([]float64) (float64, error) { return 0, nil })
	checkTest(t, !(len(missing) != 1 || !strings.Contains(missing[0], "no rows")), "missing rows: %v", missing)
	_, wrong := collectReplay(t, "homogeneous_density", func([]float64) (float64, error) {
		return 0, &InvalidInputError{Name: "slip", Reason: "wrong input"}
	})
	checkTest(t, !(len(wrong) != 81), "wrong input name not rejected for every row: %d", len(wrong))
}

func TestReplayHelperBounds(t *testing.T) {
	checkTest(t, !(within(math.NaN(), 1) || within(0, math.NaN()) || !within(1, 1) || !closeValue(1.0, 1+eps[float64](), 1)), "inclusive or NaN bounds changed")
	checkTest(t, !(_, ok := opt("-"); ok), "dash is absent")
	checkTest(t, !(v, ok := opt("0.5"); !ok || v != 0.5), "optional number")
	checkTest(t, !(!math.IsNaN(num("nan")) || !math.IsInf(num("inf"), 1) || !math.IsInf(num("-inf"), -1)), "special numbers")
	checkTest(t, !(eps[float32]() != 0x1p-23 || eps[float64]() != 0x1p-52), "epsilon changed")
	if isError("InvalidInput:x", &InvalidInputError{Name: "slip"}) || isError("NoValue", nil) ||
		!isError("NoValue", &NoValueError{}) {
		t.Fatal("error matching changed")
	}
	captured := &replayErrors{}
	finish(captured, "none", nil)
	checkTest(t, !(len(captured.messages) != 0), "empty failures reported")
}

// checkTest keeps property and replay guard assertions consistent.
func checkTest(t *testing.T, ok bool, format string, a ...any) {
 t.Helper()
 if !ok {
  t.Errorf(format, a...)
 }
}
