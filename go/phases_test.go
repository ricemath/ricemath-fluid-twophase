package fluidtwophase

import (
	"errors"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-fluid-twophase-rust/go/internal/fixture"
)

func requirePhaseError(t *testing.T, err error, name, reason string) {
	t.Helper()
	var input *InvalidInputError
	if !errors.Is(err, ErrInvalidInput) || !errors.As(err, &input) || input.Name != name || input.Reason != reason {
		t.Fatalf("got %v; want InvalidInput(%s, %s)", err, name, reason)
	}
}

// Given competing invalid properties, construction reports the first Rust rule.
func TestPhasesRulesInOrder(t *testing.T) {
	phaseRules[float32](t)
	phaseRules[float64](t)
}

func phaseRules[T Float](t *testing.T) {
	t.Helper()
	p, err := NewPhases(T(1000), T(1), T(0.001), T(0.001))
	if err != nil || p.RhoLiquid() != 1000 || p.RhoGas() != 1 || p.MuLiquid() != T(0.001) || p.MuGas() != p.MuLiquid() {
		t.Fatalf("equal viscosities/accessors: %+v, %v", p, err)
	}
	for _, tc := range []struct {
		args         [4]float64
		name, reason string
	}{
		{[4]float64{math.NaN(), 1, -1, 1e-5}, "rho_liquid", "must be finite"},
		{[4]float64{1000, 1, 0, 1e-5}, "mu_liquid", "must be greater than 0"},
		{[4]float64{1000, 1000, 1e-3, 1e-5}, "rho_gas", "must be less than rho_liquid"},
		{[4]float64{1000, 1, 1e-3, 2e-3}, "mu_gas", "must be at most mu_liquid"},
		{[4]float64{1000, 1000, 0, 0}, "mu_liquid", "must be greater than 0"},
		{[4]float64{1000, 1000, 1e-3, 0}, "mu_gas", "must be greater than 0"},
		{[4]float64{1000, 1000, 1e-3, 2e-3}, "rho_gas", "must be less than rho_liquid"},
	} {
		_, err := NewPhases(T(tc.args[0]), T(tc.args[1]), T(tc.args[2]), T(tc.args[3]))
		requirePhaseError(t, err, tc.name, tc.reason)
	}
	for i, name := range []string{"rho_liquid", "rho_gas", "mu_liquid", "mu_gas"} {
		for _, bad := range []float64{math.NaN(), math.Inf(1), math.Inf(-1), -1, 0, math.Copysign(0, -1)} {
			a := [4]T{1000, 1, 1e-3, 1e-5}
			a[i] = T(bad)
			_, err := NewPhases(a[0], a[1], a[2], a[3])
			reason := "must be finite"
			switch bad {
			case 0:
				reason = "must be greater than 0"
			case -1:
				reason = "must be at least 0"
			}
			requirePhaseError(t, err, name, reason)
		}
	}
}

// Given both reference tables, construction replays their phase property checks.
func TestPhasesFixtureReplay(t *testing.T) {
	replayPhases[float64](t, "values.tsv")
	replayPhases[float32](t, "values_f32.tsv")
}

func replayPhases[T Float](t *testing.T, name string) {
	t.Helper()
	table, err := fixture.Read("../tests/fixtures/" + name)
	if err != nil {
		t.Fatal(err)
	}
	valid, invalid := 0, 0
	for _, row := range table.Rows {
		function := row[table.Col("function")]
		if function != "zivi_void_fraction" && function != "friedel_multiplier" {
			continue
		}
		args, err := fixture.Floats(row[table.Col("args")], " ")
		if err != nil || len(args) < 5 {
			t.Fatalf("arguments: %v, %v", args, err)
		}
		p, err := NewPhases(T(args[1]), T(args[2]), T(args[3]), T(args[4]))
		want := row[table.Col("error")]
		switch want {
		case "InvalidInput:rho_liquid", "InvalidInput:rho_gas", "InvalidInput:mu_liquid", "InvalidInput:mu_gas":
			var input *InvalidInputError
			if !errors.Is(err, ErrInvalidInput) || !errors.As(err, &input) || input.Name != strings.TrimPrefix(want, "InvalidInput:") {
				t.Fatalf("%s: got %v, want %s", function, err, want)
			}
			invalid++
		default:
			if err != nil {
				t.Fatalf("%s: %v", function, err)
			}
			if p.RhoLiquid() != T(args[1]) || p.RhoGas() != T(args[2]) || p.MuLiquid() != T(args[3]) || p.MuGas() != T(args[4]) {
				t.Fatal("property changed")
			}
			valid++
		}
	}
	if valid == 0 || invalid == 0 {
		t.Fatal("empty replay route")
	}
	t.Logf("%s Phases replay: valid=%d invalid=%d", name, valid, invalid)
}

func TestPhasesFloatHelpers(t *testing.T) {
	floatHelpers[float32](t, true)
	floatHelpers[float64](t, false)
	type named32 float32
	if !is32[named32]() {
		t.Fatal("named float32")
	}
}

func floatHelpers[T Float](t *testing.T, narrow bool) {
	t.Helper()
	expectedEpsilon := math.Ldexp(1, -52)
	if narrow {
		expectedEpsilon = math.Ldexp(1, -23)
	}
	if is32[T]() != narrow || float64(epsilon[T]()) != expectedEpsilon || fromF64[T](0.1) != T(0.1) || toF64(T(0.5)) != 0.5 {
		t.Fatal("conversions")
	}
	floatSpecialValues[T](t)
	if fmin(T(1), T(2)) != 1 || fmax(T(3), T(2)) != 3 || abs(T(-2.5)) != 2.5 || sqrt(T(9)) != 3 || cbrt(T(8)) != 2 || powf(T(2), T(10)) != 1024 {
		t.Fatal("math wrappers")
	}
}

func floatSpecialValues[T Float](t *testing.T) {
	t.Helper()
	nan, negzero := T(math.NaN()), T(math.Copysign(0, -1))
	if !isNaN(nan) || isNaN(T(1)) || isFinite(nan) || isFinite(T(math.Inf(1))) || !isFinite(T(1)) {
		t.Fatal("flags")
	}
	if fmin(nan, T(2)) != 2 || fmax(nan, T(2)) != 2 || !isNaN(fmin(T(2), nan)) || !isNaN(fmax(T(2), nan)) {
		t.Fatal("NaN selection")
	}
	if !math.Signbit(float64(fmin(T(0), negzero))) || !math.Signbit(float64(fmax(T(0), negzero))) || math.Signbit(float64(abs(negzero))) {
		t.Fatal("signed zero")
	}
}

func TestPhasesInputChecks(t *testing.T) {
	inputChecks[float32](t)
	inputChecks[float64](t)
}

func inputChecks[T Float](t *testing.T) {
	t.Helper()
	if checkFinite("v", T(-1)) != nil || checkNonNegative("v", T(math.Copysign(0, -1))) != nil || checkPositive("v", T(1e-30)) != nil || checkBetween("v", T(1), 1, math.MaxFloat64) != nil {
		t.Fatal("valid check rejected")
	}
	for _, tc := range []struct {
		err    error
		reason string
	}{
		{checkFinite("v", T(math.NaN())), "must be finite"},
		{checkNonNegative("v", T(-1)), "must be at least 0"},
		{checkPositive("v", T(-1)), "must be at least 0"},
		{checkPositive("v", T(0)), "must be greater than 0"},
		{checkBetween("v", T(math.Inf(1)), 1, math.MaxFloat64), "must be finite"},
		{checkBetween("v", T(1.5), -1, 1), "outside its interval"},
		{checkBetween("v", T(0), math.NaN(), 1), "outside its interval"},
		{checkFraction("v", T(math.NaN()), true), "must be finite"},
		{checkFraction("v", T(-0.5), true), "outside its interval"},
		{checkFraction("v", T(1.5), false), "outside its interval"},
		{checkFraction("v", T(0), true), "must be greater than 0 and less than 1"},
		{checkFraction("v", T(1), true), "must be greater than 0 and less than 1"},
	} {
		requirePhaseError(t, tc.err, "v", tc.reason)
	}
	for _, v := range []T{0, 0.5, 1} {
		if checkFraction("v", v, false) != nil {
			t.Fatal("closed interval")
		}
	}
	if checkFraction("v", T(0.5), true) != nil {
		t.Fatal("open interval")
	}
}
