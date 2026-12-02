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

// Given each fixture type, replay the five values.tsv flow functions.
func replayFlow[T Float](t *testing.T, want [5]flowCase) {
	t.Helper()
	fs := []func([]T) (T, error){
		func(a []T) (T, error) { return withPhases(a, 1, func(p Phases[T]) (T, error) { return SuperficialGasVelocity(a[0], p, a[5]) }) },
		func(a []T) (T, error) { return withPhases(a, 1, func(p Phases[T]) (T, error) { return SuperficialLiquidVelocity(a[0], p, a[5]) }) },
		func(a []T) (T, error) { return EquilibriumQuality(a[0], a[1], a[2]) },
		func(a []T) (T, error) { return withPhases(a, 1, func(p Phases[T]) (T, error) { return SlipQuality(a[0], p, a[5]) }) },
		func(a []T) (T, error) { return withPhases(a, 2, func(p Phases[T]) (T, error) { return SlipRatio(a[0], a[1], p) }) },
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

func flowCases() [5]flowCase {
	return [5]flowCase{{"superficial_gas_velocity", 144, 24}, {"superficial_liquid_velocity", 144, 24}, {"equilibrium_quality", 34, 10}, {"slip_quality", 81, 25}, {"slip_ratio", 64, 24}}
}

func TestSuperficialGasVelocityReplayF64(t *testing.T) { replayFlow[float64](t, flowCases()) }
func TestSuperficialGasVelocityReplayF32(t *testing.T) { replayFlow[float32](t, flowCases()) }

// Given flow_2.tsv, replay drift_flux_quality and total_superficial_velocity.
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
		if want != "-" {
			errs[fn]++
			checkTest(&s.failures, isError(want, err), "%s: expected %s, got %g, %v", at, want, y, err)
		} else if err != nil {
			s.failures = append(s.failures, at+": unexpected error "+err.Error())
		} else {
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
	p, _ := NewPhases(958.35, 0.5975, 2.82e-4, 1.227e-5)
	return p
}

// Given water and steam, SlipQuality and SlipRatio invert SlipVoidFraction (route P).
func TestSlipQualitySlipRatioRoundTrip(t *testing.T) {
	high, _ := NewPhases(700.0, 35.0, 8e-5, 2e-5)
	for _, tc := range []struct {
		p       Phases[float64]
		amplify bool // near-unit void fractions amplify forward rounding.
	}{{high, false}, {waterSteam(), true}} {
		for _, x := range []float64{1e-6, 0.1, 0.5, 0.9} {
			for _, slip := range []float64{1, 2.5} {
				alpha, _ := SlipVoidFraction(x, tc.p, slip)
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

// Given both superficial velocities, their density-weighted sum recovers the mass flux.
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

// Given saturation enthalpies, EquilibriumQuality has exact endpoints and no clamp.
func TestEquilibriumQualityLimits(t *testing.T) {
	zero, e0 := EquilibriumQuality(400.0, 400, 2600)
	one, e1 := EquilibriumQuality(2600.0, 400, 2600)
	low, e2 := EquilibriumQuality(100.0, 400, 2600)
	high, e3 := EquilibriumQuality(3000.0, 400, 2600)
	checkTest(t, e0 == nil && e1 == nil && e2 == nil && e3 == nil && zero == 0 && one == 1 && low < 0 && high > 1, "%v %v %v %v", zero, one, low, high)
}

// Given invalid inputs, the first invalid argument in signature order is reported.
func TestSlipRatioInputErrorsNameFirstInvalidArgument(t *testing.T) {
	p, nan := waterSteam(), math.NaN()
	_, e1 := EquilibriumQuality(1.0, 2, 2)
	_, e2 := EquilibriumQuality(nan, nan, nan)
	_, e3 := EquilibriumQuality(1, nan, nan)
	_, e4 := SuperficialGasVelocity(-1, p, -1)
	_, e5 := SuperficialLiquidVelocity(-1, p, -1)
	_, e6 := SlipQuality(-1, p, -1)
	for i, tc := range []struct {
		err  error
		name string
	}{{e1, "h_gas"}, {e2, "enthalpy"}, {e3, "h_liquid"}, {e4, "x"}, {e5, "x"}, {e6, "alpha"}} {
		checkTest(t, isError("InvalidInput:"+tc.name, tc.err), "case %d: %v", i, tc.err)
	}
	for _, v := range []float64{0, 1} {
		_, ex := SlipRatio(v, 0.5, p)
		_, ea := SlipRatio(0.5, v, p)
		checkTest(t, isError("InvalidInput:x", ex) && isError("InvalidInput:alpha", ea), "v=%g: %v %v", v, ex, ea)
	}
}

// Given a refused drift-flux input, errors.As gives the input name of the Rust error.
func TestDriftFluxQualityRefusalsNameTheInput(t *testing.T) {
	p := waterSteam()
	for _, tc := range []struct {
		name                    string
		alpha, flux, c0, drift float64
	}{{"alpha", 2, 300, 1, 0}, {"mass_flux", 0.5, 0, 1, 0}, {"c0", 0.5, 300, 0.5, 0}, {"drift_velocity", 0.5, 300, 1, -1}} {
		_, err := DriftFluxQuality(tc.alpha, p, tc.flux, tc.c0, tc.drift)
		checkTest(t, isError("InvalidInput:"+tc.name, err), "%s: %v", tc.name, err)
	}
	_, err := DriftFluxQuality(0.9, p, 5000, 1.13, 0)
	checkTest(t, isError("NoValue", err), "no quality: %v", err)
}

// Given known values, drift-flux and slip quality agree at c0=1 and the total velocity is G/rho.
func TestDriftFluxQualityRouteP(t *testing.T) {
	p, _ := NewPhases(1000.0, 2.0, 1e-3, 1e-5)
	x0, err := DriftFluxQuality(0, p, 300, 1, 0)
	checkTest(t, err == nil && x0 == 0, "x0=%g %v", x0, err)
	d, e1 := DriftFluxQuality(0.3, p, 300, 1, 0)
	s, e2 := SlipQuality(0.3, p, 1)
	checkTest(t, e1 == nil && e2 == nil && within(math.Abs(d-s), 4*eps[float64]()), "d=%g s=%g", d, s)
	rho, _ := HomogeneousDensity(0.37, p)
	j, err := TotalSuperficialVelocity(0.37, p, 300)
	checkTest(t, err == nil && closeValue(j, 300/rho, 8), "j=%g", j)
}
