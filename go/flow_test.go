package fluidtwophase

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-fluid-twophase-rust/go/internal/fixture"
)

type flowCase struct {
	name         string
	rows, errors int
}

func replayFlow[T Float](t *testing.T, want []flowCase) {
	t.Helper()
	fs := []func([]T) (T, error){
		func(a []T) (T, error) {
			return withPhases(a, 1, func(p Phases[T]) (T, error) { return SuperficialGasVelocity(a[0], p, a[5]) })
		},
		func(a []T) (T, error) {
			return withPhases(a, 1, func(p Phases[T]) (T, error) { return SuperficialLiquidVelocity(a[0], p, a[5]) })
		},
		func(a []T) (T, error) { return EquilibriumQuality(a[0], a[1], a[2]) },
		func(a []T) (T, error) {
			return withPhases(a, 1, func(p Phases[T]) (T, error) { return SlipQuality(a[0], p, a[5]) })
		},
		func(a []T) (T, error) {
			return withPhases(a, 2, func(p Phases[T]) (T, error) { return SlipRatio(a[0], a[1], p) })
		},
	}
	for i, tc := range want {
		r := replay(t, tc.name, fs[i])
		checkTest(t, r.rows == tc.rows && r.errorRows == tc.errors, "%s: %+v", tc.name, r)
	}
}

func withPhases[T Float](a []T, i int, f func(Phases[T]) (T, error)) (T, error) {
	p, err := phases(a, i)
	if err != nil {
		return 0, err
	}
	return f(p)
}

var flowCases = [5]flowCase{{"superficial_gas_velocity", 144, 24}, {"superficial_liquid_velocity", 144, 24}, {"equilibrium_quality", 34, 10}, {"slip_quality", 81, 25}, {"slip_ratio", 64, 24}}

func TestSuperficialGasVelocityReplayF64(t *testing.T) { replayFlow[float64](t, flowCases[:]) }
func TestSuperficialGasVelocityReplayF32(t *testing.T) { replayFlow[float32](t, flowCases[:]) }

func replayFlow2[T Float](t *testing.T, file string, driftErrors int) {
	t.Helper()
	table, err := fixture.Read("../tests/data/" + file)
	if err != nil {
		t.Fatal(err)
	}
	s := replayState{last: make(map[string]replayPrevious)}
	rows, errs := map[string]int{}, map[string]int{}
	for _, row := range table.Rows {
		fn := row[table.Col("function")]
		a := args[T](table, row)
		y, err := withPhases(a, 1, func(p Phases[T]) (T, error) {
			if fn == "drift_flux_quality" {
				return DriftFluxQuality(a[0], p, a[5], a[6], a[7])
			}
			return TotalSuperficialVelocity(a[0], p, a[5])
		})
		rows[fn]++
		at := file + " " + fn + " " + row[table.Col("args")]
		want := row[table.Col("error")]
		if want == "-" && fn == "drift_flux_quality" && num(row[table.Col("o")]) > 1 {
			want = "NoValue" // The oracle value lies outside [0,1]: the Rust test expects NoValue.
		}
		switch {
		case want != "-":
			errs[fn]++
			checkTest(&s.failures, isError(want, err), "%s: expected %s, got %g, %v", at, want, y, err)
		case err != nil:
			s.failures = append(s.failures, at+": unexpected error "+err.Error())
		default:
			valueRow[T](&s, table, row, at, float64(y))
		}
	}
	finish(t, file, s.failures)
	t.Logf("%s: rows %v errors %v report %+v", file, rows, errs, s.report)
	checkTest(t, rows["drift_flux_quality"] == 134 && errs["drift_flux_quality"] == driftErrors, "drift rows %v errors %v", rows, errs)
	checkTest(t, rows["total_superficial_velocity"] == 26 && errs["total_superficial_velocity"] == 6, "total rows %v errors %v", rows, errs)
}

func TestDriftFluxQualityReplayF64(t *testing.T) { replayFlow2[float64](t, "flow_2.tsv", 42) }
func TestDriftFluxQualityReplayF32(t *testing.T) { replayFlow2[float32](t, "flow_2_f32.tsv", 43) }

func waterSteam() Phases[float64] {
	p, err := NewPhases(958.35, 0.5975, 2.82e-4, 1.227e-5)
	if err != nil {
		panic(err)
	}
	return p
}

func TestSlipQualitySlipRatioRoundTrip(t *testing.T) {
	high, err := NewPhases(700.0, 35.0, 8e-5, 2e-5)
	if err != nil {
		t.Fatal(err)
	}
	for _, tc := range []struct {
		p       Phases[float64]
		amplify bool // near-unit void fractions amplify forward rounding.
	}{{high, false}, {waterSteam(), true}} {
		for _, x := range []float64{1e-6, 0.1, 0.5, 0.9} {
			for _, slip := range []float64{1, 2.5} {
				alpha, err := SlipVoidFraction(x, tc.p, slip)
				if err != nil {
					t.Fatal(err)
				}
				qBound, sBound := 64*eps[float64]()*x, 64*eps[float64]()*slip
				if tc.amplify {
					qBound *= (1 - x) / (1 - alpha)
					sBound /= 1 - alpha
				}
				q, err := SlipQuality(alpha, tc.p, slip)
				checkTest(t, err == nil && within(math.Abs(q-x), qBound), "x=%g slip=%g q=%g", x, slip, q)
				if x < 0.9 {
					s, err := SlipRatio(x, alpha, tc.p)
					checkTest(t, err == nil && within(math.Abs(s-slip), sBound), "x=%g slip=%g s=%g", x, slip, s)
				}
			}
		}
	}
}

func TestSuperficialGasVelocityMassFluxBalance(t *testing.T) {
	p := waterSteam()
	for _, x := range []float64{0, 1e-6, 0.1, 0.5, 0.9, 1} {
		for _, g := range []float64{0, 1e-20, 1, 1000, 1e20} {
			gas, e1 := SuperficialGasVelocity(x, p, g)
			liquid, e2 := SuperficialLiquidVelocity(x, p, g)
			got := p.RhoGas()*gas + p.RhoLiquid()*liquid
			checkTest(t, e1 == nil && e2 == nil && within(math.Abs(got-g), 4*eps[float64]()*g), "x=%g g=%g got=%g", x, g, got)
		}
	}
}

func TestEquilibriumQualityLimits(t *testing.T) {
	for _, tc := range []struct{ h, lo, hi float64 }{{400, 0, 0}, {2600, 1, 1}, {100, -math.MaxFloat64, 0}, {3000, 1, math.MaxFloat64}} {
		q, err := EquilibriumQuality(tc.h, 400, 2600)
		ok := err == nil && q >= tc.lo && q <= tc.hi
		checkTest(t, ok && (tc.h == 100 || tc.h == 3000 || q == tc.lo), "h=%g q=%g %v", tc.h, q, err)
	}
}
