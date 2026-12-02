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
