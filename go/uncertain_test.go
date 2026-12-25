package fluidtwophase

import (
	"errors"
	"math"
	"os"
	"strings"
	"testing"
)

func testMeta() Meta {
	return Meta{Names: []string{"a", "b"}, Lo: []float64{0, 0}, Hi: []float64{10, 10}}
}

func TestPropagateCorrelatedAndExact(t *testing.T) {
	m := []Measured[float64]{{Value: 1, StdDev: 0.1}, {Value: 2, StdDev: 0.2}}
	sel := Side[float64]{Value: 5, Gradient: []float64{3, -2}}
	r, err := Propagate(m, nil, testMeta(), sel, nil, nil)
	if err != nil || math.Abs(r.StdDev-math.Hypot(0.3, 0.4)) > 1e-15 {
		t.Fatalf("identity: %v %v", r, err)
	}
	corr := [][]float64{{1, 0.5}, {0.5, 1}}
	r, err = Propagate(m, corr, testMeta(), sel, nil, nil)
	want := math.Sqrt(0.09 + 0.16 + 2*0.5*0.3*-0.4)
	if err != nil || math.Abs(r.StdDev-want) > 1e-15 {
		t.Fatalf("correlated: %v %v want %v", r, err, want)
	}
	exact := []Measured[float64]{Exact(1.0), {Value: 2, StdDev: 0.2}}
	r, err = Propagate(exact, nil, testMeta(), sel, nil, nil)
	if err != nil {
		t.Fatalf("exact input: %v", err)
	}
	if math.Abs(r.StdDev-0.4) > 1e-15 || len(r.Gradient) != 2 || r.Gradient[0] != 3 {
		t.Fatalf("exact input: %v", r)
	}
	r, err = Propagate([]Measured[float64]{Exact(1.0), Exact(2.0)}, nil, testMeta(), sel, nil, nil)
	if err != nil || r.StdDev != 0 {
		t.Fatalf("all exact: %v %v", r, err)
	}
	if _, err = Propagate(m, [][]float64{{1, 2}, {2, 1}}, testMeta(), sel, nil, nil); err == nil {
		t.Fatal("matrix that is not positive semidefinite accepted")
	}
}

func TestInvalidStdDevs(t *testing.T) {
	for _, bad := range []float64{-1, math.Inf(1), math.NaN()} {
		m := []Measured[float64]{{Value: 1, StdDev: 0.1}, {Value: 2, StdDev: bad}}
		_, err := Propagate(m, nil, testMeta(), Side[float64]{Gradient: []float64{1, 1}}, nil, nil)
		var e *BadStdDevError
		if !errors.As(err, &e) || e.Input != "b" || !strings.Contains(err.Error(), "std_dev") {
			t.Fatalf("std %v: %v", bad, err)
		}
		if _, err := NewMeasured(1.0, bad); !errors.As(err, &e) {
			t.Fatalf("NewMeasured %v: %v", bad, err)
		}
	}
}

func TestRangeBoundaries(t *testing.T) {
	m := []Measured[float64]{{Value: 9.5, StdDev: 0.5}, {Value: 5, StdDev: 0.1}}
	r, err := Propagate(m, nil, testMeta(), Side[float64]{Value: 1, Gradient: []float64{1, 1}}, nil, nil)
	if err != nil || r.Warning == nil || r.Warning.Kind != "near_limit" || r.Warning.Input != "a" ||
		!strings.Contains(r.String(), "near_limit: a") {
		t.Fatalf("%v %v", r, err)
	}
	plain := &InvalidInputError{Name: "a", Reason: "above range"}
	_, err = Propagate(m, nil, testMeta(), Side[float64]{Gradient: []float64{1, 1}}, plain, nil)
	if !errors.Is(err, ErrInvalidInput) || !errors.Is(err, plain) {
		t.Fatalf("plain error: %v", err)
	}
}

func seamFixture(step float64) ([]Measured[float64], Side[float64], []Seam[float64]) {
	m := []Measured[float64]{{Value: 1, StdDev: 0.1}, {Value: 2, StdDev: 0.2}}
	sel := Side[float64]{Value: 5, Gradient: []float64{3, -2}}
	other := Side[float64]{Value: 5 + step, Gradient: []float64{1, 1}}
	margin := Side[float64]{Value: 0.05, Gradient: []float64{1, 0}}
	return m, sel, []Seam[float64]{{Input: "a", Margin: margin, Other: other}}
}

func TestSeamCornersWithLinkedInputs(t *testing.T) {
	m, sel, seams := seamFixture(1e-6)
	corr := [][]float64{{1, 0.5}, {0.5, 1}}
	r, err := Propagate(m, corr, testMeta(), sel, nil, seams)
	if err != nil || r.Warning == nil || r.Warning.Kind != "near_limit" || r.Warning.Input != "a" {
		t.Fatalf("%v %v", r, err)
	}
	uOther := math.Sqrt(0.01 + 0.04 + 2*0.5*0.1*0.2)
	uSel := math.Sqrt(0.09 + 0.16 + 2*0.5*0.3*-0.4)
	u := math.Max(uOther, uSel)
	if math.Abs(r.StdDev-(u+1e-6)) > 1e-12 {
		t.Fatalf("std %v want %v", r.StdDev, u+1e-6)
	}
	if math.Abs(r.Gradient[0]-3*(u+1e-6)/uSel) > 1e-12 {
		t.Fatalf("gradient not scaled: %v", r.Gradient)
	}
	// two nearby seams: the combination is also compared
	two := append([]Seam[float64]{seams[0]}, Seam[float64]{
		Input: "b", Margin: Side[float64]{Value: 0, Gradient: []float64{0, 1}},
		Other: Side[float64]{Value: 5 + 1e-6, Gradient: []float64{10, 10}},
	})
	r, err = Propagate(m, nil, testMeta(), sel, nil, two)
	if err != nil || r.StdDev < math.Hypot(1, 2) {
		t.Fatalf("combination: %v %v", r, err)
	}
	// zero uncertainty at the seam itself
	ex := []Measured[float64]{Exact(1.0), Exact(2.0)}
	zero := []Seam[float64]{{Input: "a", Margin: Side[float64]{Gradient: []float64{1, 0}}, Other: Side[float64]{Value: 5, Gradient: []float64{1, 1}}}}
	r, err = Propagate(ex, nil, testMeta(), sel, nil, zero)
	if err != nil || r.StdDev != 0 || r.Warning == nil || r.Gradient[0] != 3 {
		t.Fatalf("zero: %v %v", r, err)
	}
}

func TestSeamJumpAvailability(t *testing.T) {
	m, sel, seams := seamFixture(0.5)
	jump := PropagateOutput(m, nil, testMeta(), sel, nil, seams)
	var ue *UnavailableError
	if !errors.As(jump.Err, &ue) || !math.IsNaN(jump.Value) || !math.IsNaN(jump.StdDev) {
		t.Fatalf("%v", jump)
	}
	ok := PropagateOutput(m, nil, testMeta(), sel, nil, nil)
	if ok.Err != nil || math.IsNaN(ok.Value) {
		t.Fatalf("unaffected: %v", ok)
	}
	if err := Classify([]Result[float64]{jump, ok}); err != nil {
		t.Fatalf("one usable output: %v", err)
	}
	if err := Classify([]Result[float64]{jump}); !errors.As(err, &ue) {
		t.Fatalf("single output: %v", err)
	}
	if err := Classify([]Result[float64]{jump, jump}); !errors.As(err, &ue) {
		t.Fatalf("all lost: %v", err)
	}
	if _, err := Propagate(m, nil, testMeta(), sel, nil, seams); !errors.As(err, &ue) {
		t.Fatalf("function error: %v", err)
	}
}

func TestSharedImplementationGuardrails(t *testing.T) {
	mod, err := os.ReadFile("go.mod")
	if err != nil || strings.Contains(string(mod), "require") {
		t.Fatalf("go.mod must have no dependency: %v", err)
	}
	src, err := os.ReadFile("uncertain.go")
	if err != nil {
		t.Fatal(err)
	}
	for _, bad := range []string{"import \"C\"", "net/http", "os/exec", "github.com"} {
		if strings.Contains(string(src), bad) {
			t.Fatalf("uncertain.go contains %q", bad)
		}
	}
}
