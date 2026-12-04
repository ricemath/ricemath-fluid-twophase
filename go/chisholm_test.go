package fluidtwophase

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-fluid-twophase-rust/go/internal/fixture"
)

var maxF64, minF64 = math.MaxFloat64, 2.2250738585072014e-308

type chisholmCase struct {
	name         string
	rows, errors int
}

// Given each fixture type, replay the four values.tsv functions.
func replayChisholm[T Float](t *testing.T, want [4]chisholmCase) {
	t.Helper()
	fs := []func([]T) (T, error){
		func(a []T) (T, error) { return MartinelliParameter(a[0], a[1]) },
		func(a []T) (T, error) { return ChisholmLiquidMultiplier(a[0], a[1]) },
		func(a []T) (T, error) { return ChisholmGasMultiplier(a[0], a[1]) },
		func(a []T) (T, error) { return LockhartMartinelliGradient(a[0], a[1], a[2]) },
	}
	for i, tc := range want {
		r := replay(t, tc.name, fs[i])
		checkTest(t, r.rows == tc.rows && r.errorRows == tc.errors, "%s: %+v", tc.name, r)
	}
}

func TestChisholmReplay(t *testing.T) {
	t.Run("f64", func(t *testing.T) {
		replayChisholm[float64](t, [4]chisholmCase{{"martinelli_parameter", 35, 7}, {"chisholm_liquid_multiplier", 72, 7}, {"chisholm_gas_multiplier", 76, 6}, {"lockhart_martinelli_gradient", 79, 9}})
	})
	t.Run("f32", func(t *testing.T) {
		replayChisholm[float32](t, [4]chisholmCase{{"martinelli_parameter", 35, 7}, {"chisholm_liquid_multiplier", 72, 12}, {"chisholm_gas_multiplier", 76, 11}, {"lockhart_martinelli_gradient", 79, 9}})
	})
}

// Given chisholm_b.tsv, replay the three B functions by function name.
func replayChisholmB[T Float](t *testing.T, file string) {
	t.Helper()
	table, err := fixture.Read("../tests/data/" + file)
	if err != nil {
		t.Fatal(err)
	}
	s := replayState{last: make(map[string]replayPrevious)}
	counts, errs := map[string]int{}, map[string]int{}
	for _, row := range table.Rows {
		fn := row[table.Col("function")]
		a := args[T](table, row)
		var y T
		var err error
		switch fn {
		case "chisholm_b_coefficient":
			y, err = ChisholmBCoefficient(a[0], a[1])
		case "chisholm_b_multiplier":
			y, err = ChisholmBMultiplier(a[0], a[1], a[2], a[3])
		case "chisholm_b_gradient":
			y, err = ChisholmBGradient(a[0], a[1], a[2], a[3])
		default:
			t.Fatalf("unknown function %s", fn)
		}
		at := file + " " + fn + " " + row[table.Col("args")]
		if want := row[table.Col("error")]; want != "-" {
			errs[fn]++
			checkTest(&s.failures, isError(want, err), "%s: expected %s, got %g, %v", at, want, y, err)
			continue
		}
		counts[fn]++
		if err != nil {
			s.failures = append(s.failures, at+": unexpected error "+err.Error())
			continue
		}
		valueRow[T](&s, table, row, at, float64(y))
	}
	finish(t, file, s.failures)
	t.Logf("%s: values %v errors %v report %+v", file, counts, errs, s.report)
	for _, fn := range []string{"chisholm_b_coefficient", "chisholm_b_multiplier", "chisholm_b_gradient"} {
		checkTest(t, counts[fn] == 15, "%s: %d value rows", fn, counts[fn])
	}
	checkTest(t, errs["chisholm_b_coefficient"] == 8 && errs["chisholm_b_multiplier"] == 16 && errs["chisholm_b_gradient"] == 16, "error rows %v", errs)
}

func chisholmBProperties[T Float](t *testing.T) {
	t.Helper()
	for _, gamma := range []T{2, 9.5, 10, 28, 60} {
		previous := T(math.MaxFloat32)
		for _, flux := range []T{100, 500, 501, 600, 601, 1899, 1900, 5000} {
			b, err := ChisholmBCoefficient(gamma, flux)
			gas := T(gamma * gamma)
			m0, e0 := ChisholmBMultiplier(0, 1, gas, flux)
			me, ee := ChisholmBMultiplier(0.3, gas, gas, flux)
			ge, eg := ChisholmBGradient(0.3, gas, gas, flux)
			checkTest(t, err == nil && b <= previous && e0 == nil && m0 == 1 && ee == nil && me == 1 && eg == nil && ge == gas,
				"gamma %v flux %v: b=%v previous=%v m0=%v me=%v ge=%v", gamma, flux, b, previous, m0, me, ge)
			previous = b
		}
	}
	_, err := ChisholmBGradient(T(math.NaN()), 0, 0, 0)
	checkTest(t, isError("InvalidInput:x", err), "x: %v", err)
	_, err = ChisholmBMultiplier[T](0, 0, 0, 0)
	checkTest(t, isError("InvalidInput:dp_liquid_only", err), "dp_liquid_only: %v", err)
	big := T(math.MaxFloat32)
	if !is32[T]() {
		big = T(maxF64)
	}
	small := T(1.1754944e-38)
	if !is32[T]() {
		small = T(minF64)
	}
	for _, liquid := range []T{small, small * epsilon[T]()} {
		_, err = ChisholmBMultiplier(1, liquid, big, 1)
		checkTest(t, isError("NoValue", err), "liquid %g: %v", liquid, err)
	}
}

func TestChisholmBRoutesOXPPrecisions(t *testing.T) {
	t.Run("f64", func(t *testing.T) {
		replayChisholmB[float64](t, "chisholm_b.tsv")
		chisholmBProperties[float64](t)
	})
	t.Run("f32", func(t *testing.T) {
		replayChisholmB[float32](t, "chisholm_b_f32.tsv")
		chisholmBProperties[float32](t)
	})
}

func TestChisholmGasMultiplierEqualsScaledLiquidMultiplier(t *testing.T) {
	for _, m := range []float64{1e-3, 0.1, 1, 7, 1e3} {
		for _, c := range []float64{0, 5, 20} {
			gas, e1 := ChisholmGasMultiplier(m, c)
			liq, e2 := ChisholmLiquidMultiplier(m, c)
			checkTest(t, e1 == nil && e2 == nil && closeValue(gas, m*m*liq, 8), "m=%g c=%g gas=%g liquid=%g", m, c, gas, liq)
		}
	}
}

func TestLockhartMartinelliGradientEqualsEachPhaseMultiplier(t *testing.T) {
	for _, p := range [][2]float64{{100, 400}, {1e-3, 1e4}, {5, 5}} {
		m, err := MartinelliParameter(p[0], p[1])
		if err != nil {
			t.Fatal(err)
		}
		g, e := LockhartMartinelliGradient(p[0], p[1], 20)
		l, err := ChisholmLiquidMultiplier(m, 20)
		if err != nil {
			t.Fatal(err)
		}
		h, err := ChisholmGasMultiplier(m, 20)
		if err != nil {
			t.Fatal(err)
		}
		checkTest(t, e == nil && closeValue(g, p[0]*l, 16) && closeValue(g, p[1]*h, 16), "%v: g=%g", p, g)
	}
}

func TestLockhartMartinelliGradientAvoidsProductOverflowF32(t *testing.T) {
	g, err := LockhartMartinelliGradient[float32](1e30, 1e30, 20)
	checkTest(t, err == nil && closeValue(g, 2.2e31, 4), "g=%g err=%v", g, err)
}

func TestChisholmConstantsFollowLiquidThenGasRegimes(t *testing.T) {
	got := []float64{ChisholmCTT, ChisholmCVT, ChisholmCTV, ChisholmCVV}
	for i, want := range []float64{20, 12, 10, 5} {
		checkTest(t, got[i] == want, "constant %d: %g", i, got[i])
	}
}

func TestMartinelliParameterInvalidInputsNameTheArgument(t *testing.T) {
	var in *InvalidInputError
	_, err := ChisholmLiquidMultiplier(0.0, 20)
	checkTest(t, errors.As(err, &in) && in.Name == "martinelli", "martinelli: %v", err)
	_, err = MartinelliParameter(1.0, 0)
	checkTest(t, errors.As(err, &in) && in.Name == "dp_gas" && errors.Is(err, ErrInvalidInput), "dp_gas: %v", err)
	_, err = MartinelliParameter(-1.0, 1)
	checkTest(t, errors.As(err, &in) && in.Name == "dp_liquid", "dp_liquid: %v", err)
	v, err := MartinelliParameter(100.0, 400)
	checkTest(t, err == nil && v == 0.5, "value %g %v", v, err)
}
