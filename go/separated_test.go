package fluidtwophase

import (
	"math"
	"testing"

	"github.com/ricemath/ricemath-fluid-twophase-rust/go/internal/fixture"
)

func replaySeparated[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name string
		rows, errors int
		f func([]T) (T, error)
	}{
		{"void_weighted_density", 49, 21, func(a []T) (T, error) { return withPhases(a, 1, func(p Phases[T]) (T, error) { return VoidWeightedDensity(a[0], p) }) }},
		{"momentum_density", 144, 24, func(a []T) (T, error) { return withPhases(a, 2, func(p Phases[T]) (T, error) { return MomentumDensity(a[0], a[1], p) }) }},
		{"hydrostatic_gradient", 168, 28, func(a []T) (T, error) { return withPhases(a, 1, func(p Phases[T]) (T, error) { return HydrostaticGradient(a[0], p, a[5], a[6]) }) }},
		{"gas_velocity", 147, 27, func(a []T) (T, error) { return withPhases(a, 2, func(p Phases[T]) (T, error) { return GasVelocity(a[0], a[1], p, a[6]) }) }},
		{"liquid_velocity", 147, 27, func(a []T) (T, error) { return withPhases(a, 2, func(p Phases[T]) (T, error) { return LiquidVelocity(a[0], a[1], p, a[6]) }) }},
	} {
		r := replay(t, tc.name, tc.f)
		checkTest(t, r.rows == tc.rows && r.errorRows == tc.errors, "%s: %+v", tc.name, r)
	}
}

func TestGasVelocityLiquidVelocityHydrostaticGradientReplayF64(t *testing.T) { replaySeparated[float64](t) }
func TestGasVelocityLiquidVelocityHydrostaticGradientReplayF32(t *testing.T) { replaySeparated[float32](t) }

func TestGasVelocityHomogeneousRelations(t *testing.T) {
	p, _ := NewPhases(1260.0, 20.2, 2.4e-4, 1.1e-5)
	for _, x := range []float64{0.01, 0.3, 0.8} {
		alpha, e1 := HomogeneousVoidFraction(x, p)
		rho, e2 := HomogeneousDensity(x, p)
		momentum, e3 := MomentumDensity(x, alpha, p)
		gas, e4 := GasVelocity(x, alpha, p, 300)
		liquid, e5 := LiquidVelocity(x, alpha, p, 300)
		checkTest(t, firstErr(e1, e2, e3, e4, e5) == nil && closeValue(momentum, rho, 64) && closeValue(liquid, gas, 64), "x=%g rho=%g momentum=%g velocities=%g,%g", x, rho, momentum, gas, liquid)
	}
}

func TestHydrostaticGradientDensityLimitsAndSymmetry(t *testing.T) {
	p, _ := NewPhases(1260.0, 20.2, 2.4e-4, 1.1e-5)
	for _, tc := range []struct{ alpha, want float64 }{{0, p.RhoLiquid()}, {1, p.RhoGas()}} {
		y, err := VoidWeightedDensity(tc.alpha, p)
		checkTest(t, err == nil && math.Float64bits(y) == math.Float64bits(tc.want), "density limit: %g %v", y, err)
	}
	for _, alpha := range []float64{0, 0.5, 1} {
		zero, e1 := HydrostaticGradient(alpha, p, 9.8, 0)
		up, e2 := HydrostaticGradient(alpha, p, 9.8, 1)
		down, e3 := HydrostaticGradient(alpha, p, 9.8, -1)
		checkTest(t, firstErr(e1, e2, e3) == nil && math.Float64bits(zero) == 0 && math.Float64bits(down) == math.Float64bits(-up), "alpha %g: %g %g %g", alpha, zero, up, down)
	}
	_, err := MomentumDensity(0.3, 0, p)
	checkTest(t, isError("InvalidInput:alpha", err), "alpha: %v", err)
	_, err = HydrostaticGradient(0.5, p, 9.8, 1.5)
	checkTest(t, isError("InvalidInput:sin_angle", err), "angle: %v", err)
}
