package fluidtwophase

import (
	"errors"
	"math"
	"strings"
	"testing"

	"github.com/ricemath/ricemath-fluid-twophase-rust/go/internal/fixture"
)

func driftCalls[T Float]() map[string]func(T, Phases[T], []T) (T, error) {
	return map[string]func(T, Phases[T], []T) (T, error){
		"drift_flux_void_fraction":       func(x T, p Phases[T], a []T) (T, error) { return DriftFluxVoidFraction(x, p, a[0], a[1], a[2]) },
		"rouhani_axelsson_void_fraction": func(x T, p Phases[T], a []T) (T, error) { return RouhaniAxelssonVoidFraction(x, p, a[0], a[1], a[2]) },
		"gregory_scott_void_fraction":    func(x T, p Phases[T], _ []T) (T, error) { return GregoryScottVoidFraction(x, p) },
		"nicklin_wilkes_davidson_void_fraction": func(x T, p Phases[T], a []T) (T, error) {
			return NicklinWilkesDavidsonVoidFraction(x, p, a[0], a[1], a[2])
		},
		"dix_void_fraction": func(x T, p Phases[T], a []T) (T, error) { return DixVoidFraction(x, p, a[0], a[1], a[2]) },
		"rouhani_axelsson_2_void_fraction": func(x T, p Phases[T], a []T) (T, error) {
			return RouhaniAxelsson2VoidFraction(x, p, a[0], a[1], a[2], a[3])
		},
	}
}

// Each function has separate monotonic state, as fixture groups reuse arguments.
func replayVoidData[T Float](t *testing.T, file string, calls map[string]func(T, Phases[T], []T) (T, error), counts map[string][2]int) {
	t.Helper()
	table, err := fixture.Read("../tests/data/" + file)
	if err != nil {
		t.Fatal(err)
	}
	for name, f := range calls {
		wantCount, ok := counts[name]
		if !ok {
			continue
		}
		s := replayState{last: make(map[string]replayPrevious)}
		for _, row := range table.Rows {
			if row[table.Col("function")] != name {
				continue
			}
			a := args[T](table, row)
			p, err := phases(a, 1)
			var y T
			if err == nil {
				y, err = f(a[0], p, a[5:])
			}
			s.report.rows++
			want := row[table.Col("error")]
			switch {
			case want != "-":
				s.report.errorRows++
				checkTest(t, isError(want, err), "%s %s: want %s got %v", file, name, want, err)
			case err != nil:
				t.Errorf("%s %s: %v", file, name, err)
			default:
				valueRow[T](&s, table, row, file+" "+name, float64(y))
			}
		}
		finish(t, file+" "+name, s.failures)
		t.Logf("%s %s: %+v", file, name, s.report)
		checkTest(t, s.report.rows == wantCount[0] && s.report.errorRows == wantCount[1] && s.report.xRows > 0, "%s counts: %+v", name, s.report)
	}
}

func replayDrift[T Float](t *testing.T, file string) {
	t.Helper()
	calls := driftCalls[T]()
	for name, count := range map[string][2]int{"drift_flux_void_fraction": {211, 31}, "rouhani_axelsson_void_fraction": {213, 33}} {
		f := calls[name]
		r := replay(t, name, func(a []T) (T, error) {
			p, err := phases(a, 1)
			if err != nil {
				return 0, err
			}
			return f(a[0], p, a[5:])
		})
		checkTest(t, r.rows == count[0] && r.errorRows == count[1], "%s: %+v", name, r)
	}
	replayVoidData(t, file, calls, map[string][2]int{"gregory_scott_void_fraction": {47, 21}, "nicklin_wilkes_davidson_void_fraction": {59, 33}, "dix_void_fraction": {59, 33}, "rouhani_axelsson_2_void_fraction": {63, 37}})
}

func TestDriftFluxVoidFractionDixVoidFractionGregoryScottVoidFractionReplay(t *testing.T) {
	replayDrift[float64](t, "drift_2.tsv")
	replayDrift[float32](t, "drift_2_f32.tsv")
}

func TestDriftFluxVoidFractionInvalidInputsAndCheckOrder(t *testing.T) {
	p := waterSteam()
	names := map[string]string{
		"drift_flux_void_fraction":              "x mass_flux c0 drift_velocity",
		"rouhani_axelsson_void_fraction":        "x sigma mass_flux g",
		"gregory_scott_void_fraction":           "x",
		"nicklin_wilkes_davidson_void_fraction": "x mass_flux diameter g",
		"dix_void_fraction":                     "x sigma mass_flux g",
		"rouhani_axelsson_2_void_fraction":      "x sigma mass_flux diameter g",
	}
	for name, f := range driftCalls[float64]() {
		valid := map[string][]float64{
			"drift_flux_void_fraction": {0.3, 300, 1.2, 0.5}, "rouhani_axelsson_void_fraction": {0.3, 0.0589, 300, 9.80665},
			"gregory_scott_void_fraction": {0.3}, "nicklin_wilkes_davidson_void_fraction": {0.3, 300, 0.05, 9.80665},
			"dix_void_fraction": {0.3, 0.0589, 300, 9.80665}, "rouhani_axelsson_2_void_fraction": {0.3, 0.0589, 300, 0.05, 9.80665},
		}[name]
		for i, field := range strings.Fields(names[name]) {
			for _, bad := range []float64{-1, math.NaN(), math.Inf(1), math.Inf(-1)} {
				a := append([]float64(nil), valid...)
				for j := i; j < len(a); j++ {
					a[j] = bad
				}
				_, err := f(a[0], p, a[1:])
				var input *InvalidInputError
				checkTest(t, errors.As(err, &input) && input.Name == field, "%s %s: %v", name, field, err)
			}
		}
	}
	for _, tc := range []struct {
		x, flux, c0, drift float64
		field              string
	}{
		{0.3, 300, 0.9, 0, "c0"}, {0.3, 0, 1, 0, "mass_flux"}, {0.3, 300, 1, -1, "drift_velocity"},
	} {
		_, err := DriftFluxVoidFraction(tc.x, p, tc.flux, tc.c0, tc.drift)
		checkTest(t, isError("InvalidInput:"+tc.field, err), "boundary: %v", err)
	}
}

func driftProperties[T Float](t *testing.T, p Phases[T], sigma T) {
	t.Helper()
	flux, d, g := T(300), T(0.05), T(9.80665)
	for _, q := range []float64{0, 1e-6, 0.01, 0.1, 0.3, 0.5, 0.9, 0.99, 1} {
		x := T(q)
		h, err := HomogeneousVoidFraction(x, p)
		checkTest(t, err == nil, "homogeneous: %v", err)
		y, err := DriftFluxVoidFraction(x, p, flux, 1, 0)
		checkTest(t, err == nil && closeValue(y, h, 8), "homogeneous limit x=%g: %g %g %v", x, y, h, err)
		gs, err := GregoryScottVoidFraction(x, p)
		expected, e := DriftFluxVoidFraction(x, p, flux, T(1.19), 0)
		checkTest(t, err == nil && e == nil && gs == expected, "Gregory identity: %g %g", gs, expected)
		nwd, err := NicklinWilkesDavidsonVoidFraction(x, p, flux, d, g)
		checkTest(t, err == nil, "Nicklin: %v", err)
		ra2, err := RouhaniAxelsson2VoidFraction(x, p, sigma, flux, d, g)
		checkTest(t, err == nil, "Rouhani II: %v", err)
		for _, v := range [3]T{gs, nwd, ra2} {
			checkTest(t, v >= 0 && v <= h*(1+4*epsilon[T]()), "homogeneous bound x=%g: %g > %g", x, v, h)
			checkTest(t, x != 0 || v == 0, "zero endpoint: %g", v)
		}
		dix, err := DixVoidFraction(x, p, sigma, flux, g)
		checkTest(t, err == nil && dix >= 0 && dix <= 1+4*epsilon[T]() && (x != 0 || dix == 0), "Dix range: %g %v", dix, err)
		ra, err := RouhaniAxelssonVoidFraction(x, p, sigma, flux, g)
		checkTest(t, err == nil && ra >= 0 && ra <= 1 && (x != 0 || ra == 0) && (x != 1 || closeValue(ra, T(1), 4)), "Rouhani endpoints: %g %v", ra, err)
	}
}

func driftTrends[T Float](t *testing.T, p Phases[T], sigma T) {
	t.Helper()
	flux, g := T(300), T(9.80665)
	previous := T(1)
	for _, v := range []float64{0, 0.1, 0.5, 2} {
		y, err := DriftFluxVoidFraction(T(0.3), p, flux, 1, T(v))
		checkTest(t, err == nil && y < previous, "drift increase: %g %v", y, err)
		previous = y
	}
	previous = 0
	for _, v := range []float64{50, 300, 2000} {
		y, err := RouhaniAxelssonVoidFraction(T(0.2), p, sigma, T(v), g)
		checkTest(t, err == nil && y > previous && y < 1, "mass flux increase: %g %v", y, err)
		previous = y
	}
}

func TestDriftFluxVoidFractionRouhaniAxelssonVoidFractionProperties(t *testing.T) {
	for _, set := range [][5]float64{{958.35, 0.5975, 2.82e-4, 1.227e-5, 0.0589}, {1260, 20.2, 2.4e-4, 1.1e-5, 0.0087}} {
		p64 := basicPhases[float64](t, set[:4]...)
		p32 := basicPhases[float32](t, float32(set[0]), float32(set[1]), float32(set[2]), float32(set[3]))
		driftProperties(t, p64, set[4])
		driftProperties(t, p32, float32(set[4]))
		driftTrends(t, p64, set[4])
		driftTrends(t, p32, float32(set[4]))
	}
	p32 := basicPhases[float32](t, 1260, 20.2, 2.4e-4, 1.1e-5)
	p64 := basicPhases[float64](t, float64(p32.RhoLiquid()), float64(p32.RhoGas()), float64(p32.MuLiquid()), float64(p32.MuGas()))
	for _, x := range []float32{1e-6, 0.1, 0.5, 0.99} {
		a, e1 := DriftFluxVoidFraction(x, p32, 300, 1.2, 0.5)
		b, e2 := DriftFluxVoidFraction(float64(x), p64, 300, float64(float32(1.2)), 0.5)
		c, e3 := RouhaniAxelssonVoidFraction(x, p32, 0.0589, 300, 9.80665)
		d, e4 := RouhaniAxelssonVoidFraction(float64(x), p64, float64(float32(0.0589)), 300, float64(float32(9.80665)))
		checkTest(t, e1 == nil && e2 == nil && e3 == nil && e4 == nil, "precision errors: %v %v %v %v", e1, e2, e3, e4)
		for _, pair := range [][2]float64{{float64(a), b}, {float64(c), d}} {
			checkTest(t, math.Abs(pair[0]-pair[1]) <= 8*eps[float32]()*pair[1], "f32 agreement: %v", pair)
		}
	}
}
