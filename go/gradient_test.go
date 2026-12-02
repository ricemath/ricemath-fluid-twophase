package fluidtwophase

import (
	"errors"
	"math"
	"testing"

	"github.com/ricemath/ricemath-fluid-twophase-rust/go/internal/fixture"
)

func replayGradient[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name         string
		rows, errors int
		f            func([]T) (T, error)
	}{
		{"friction_gradient", 45, 15, func(a []T) (T, error) { return FrictionGradient(a[0], a[1], a[2], a[3]) }},
		{"muller_steinhagen_heck_gradient", 104, 9, func(a []T) (T, error) { return MullerSteinhagenHeckGradient(a[0], a[1], a[2]) }},
	} {
		r := replay(t, tc.name, tc.f)
		checkTest(t, r.rows == tc.rows && r.errorRows == tc.errors, "%s: %+v", tc.name, r)
	}
}

func TestFrictionGradientReplay(t *testing.T) {
	replayGradient[float64](t)
	replayGradient[float32](t)
}

func TestFrictionGradientDarcyFormAndZeroFlux(t *testing.T) {
	y, err := FrictionGradient(0.02, 300.0, 0.05, 958.35)
	checkTest(t, err == nil && closeValue(y, 0.02*300*300/(2*0.05*958.35), 4), "Darcy form: %g %v", y, err)
	y, err = FrictionGradient(0.02, 0.0, 0.05, 958.35)
	checkTest(t, err == nil && y == 0, "zero flux: %g %v", y, err)
	large, err := FrictionGradient[float32](0.02, 1e18, 0.01, 1000)
	checkTest(t, err == nil && isFinite(large), "large f32 flux: %g %v", large, err)
}

func TestMullerSteinhagenHeckGradientProperties(t *testing.T) {
	for _, pair := range [][2]float64{{100, 2000}, {0, 1}} {
		for _, x := range []float64{0, 1} {
			y, err := MullerSteinhagenHeckGradient(x, pair[0], pair[1])
			checkTest(t, err == nil && y == pair[int(x)], "endpoint %g: %g %v", x, y, err)
		}
	}
	for _, x := range []float64{0.2, 0.45, 0.7} {
		y, err := MullerSteinhagenHeckGradient(x, 250, 250)
		checkTest(t, err == nil && closeValue(y, 250*(math.Cbrt(1-x)+x*x*x), 8), "equal gradients %g: %g %v", x, y, err)
	}
	_, err := MullerSteinhagenHeckGradient(1.5, 1.0, 1.0)
	checkTest(t, isError("InvalidInput:x", err), "quality: %v", err)
}

func TestFrictionGradientAccelerationPressureChangeOrderedErrors(t *testing.T) {
	p := waterSteam()
	for _, tc := range []struct {
		names []string
		valid []float64
		f     func([]float64) (float64, error)
	}{
		{[]string{"darcy_f", "mass_flux", "diameter", "density"}, []float64{0.02, 300, 0.05, 958.35},
			func(a []float64) (float64, error) { return FrictionGradient(a[0], a[1], a[2], a[3]) }},
		{[]string{"mass_flux", "x_in", "alpha_in", "x_out", "alpha_out"}, []float64{100, 0.2, 0.4, 0.7, 0.8},
			func(a []float64) (float64, error) {
				return AccelerationPressureChange(a[0], a[1], a[2], p, a[3], a[4], p)
			}},
		{[]string{"mass_flux", "x_in", "x_out"}, []float64{100, 0.2, 0.7},
			func(a []float64) (float64, error) {
				return HomogeneousAccelerationPressureChange(a[0], a[1], p, a[2], p)
			}},
	} {
		for i, name := range tc.names {
			for _, bad := range []float64{-1, math.NaN(), math.Inf(1), math.Inf(-1)} {
				a := append([]float64(nil), tc.valid...)
				for j := i; j < len(a); j++ {
					a[j] = bad
				}
				_, err := tc.f(a)
				var input *InvalidInputError
				checkTest(t, errors.As(err, &input) && input.Name == name, "%s: %v", name, err)
			}
		}
	}
}

func TestFrictionGradientBoundaryErrors(t *testing.T) {
	for _, i := range []int{0, 2, 3} {
		a := [4]float64{0.02, 300, 0.05, 958.35}
		a[i] = 0
		_, err := FrictionGradient(a[0], a[1], a[2], a[3])
		checkTest(t, errors.Is(err, ErrInvalidInput), "zero argument %d: %v", i, err)
	}
	_, err := FrictionGradient(math.MaxFloat64, math.MaxFloat64, 1, 1)
	var noValue *NoValueError
	checkTest(t, errors.As(err, &noValue), "overflow: %v", err)
}

func replayGronnerud[T Float](t *testing.T, file string) {
	t.Helper()
	table, err := fixture.Read("../tests/data/" + file)
	if err != nil {
		t.Fatal(err)
	}
	s := replayState{last: make(map[string]replayPrevious)}
	counts := [2]int{}
	for _, row := range table.Rows {
		a := args[T](table, row)
		p, err := phases(a, 1)
		if err != nil {
			t.Fatal(err)
		}
		gradient := row[table.Col("function")] == "gronnerud_gradient"
		offset := 0
		if gradient {
			offset = 1
		}
		flux, diameter, g := a[5+offset], a[6+offset], a[7+offset]
		y, err := GronnerudMultiplier(a[0], p, flux, diameter, g)
		if gradient {
			y, err = GronnerudGradient(a[0], p, a[5], flux, diameter, g)
		}
		s.report.rows++
		want := row[table.Col("error")]
		if want != "-" {
			s.report.errorRows++
			checkTest(t, isError(want, err), "%s: %v", row, err)
			continue
		}
		if err != nil {
			t.Fatal(err)
		}
		counts[offset]++
		valueRow[T](&s, table, row, file, float64(y))
		bound := num(row[table.Col("k")]) * eps[T]() * num(row[table.Col("scale")])
		checkGronnerudProperties(t, a, p, y, offset, bound)
	}
	finish(t, file, s.failures)
	t.Logf("%s: %+v", file, s.report)
	checkTest(t, counts == [2]int{18, 18} && s.report.rows == 45 && s.report.errorRows == 9, "counts: %v %+v", counts, s.report)
}

func checkGronnerudProperties[T Float](t *testing.T, a []T, p Phases[T], y T, offset int, bound float64) {
	t.Helper()
	flux, diameter, g := a[5+offset], a[6+offset], a[7+offset]
	phi, e1 := GronnerudMultiplier(a[0], p, flux, diameter, g)
	one, e2 := GronnerudMultiplier(0, p, flux, diameter, g)
	zero, e3 := GronnerudGradient(a[0], p, 0, flux, diameter, g)
	checkTest(t, e1 == nil && e2 == nil && e3 == nil && one == 1 && zero == 0, "limits: %v", a)
	if offset == 1 {
		checkTest(t, y == T(phi*a[5]), "product: %v", a)
	}
	fr := math.Pow(float64(flux/p.RhoLiquid()), 2) / float64(T(diameter*g))
	if a[0] >= 1 && fr >= 1 {
		expect := (p.RhoLiquid() / p.RhoGas()) / powf(p.MuLiquid()/p.MuGas(), T(0.25))
		if offset == 1 {
			expect *= a[5]
		}
		checkTest(t, within(math.Abs(float64(y-expect)), bound), "gas limit: %v", a)
	}
}

func TestGronnerudMultiplierNonfiniteIntermediate(t *testing.T) {
	_, err := GronnerudMultiplier(0, waterSteam(), math.MaxFloat64, math.MaxFloat64, math.MaxFloat64)
	checkTest(t, isError("NoValue", err), "nonfinite Froude: %v", err)
}

func TestGronnerudMultiplierGronnerudGradientOracleAndFluidsRows(t *testing.T) {
	replayGronnerud[float64](t, "gronnerud.tsv")
	replayGronnerud[float32](t, "gronnerud_f32.tsv")
}
