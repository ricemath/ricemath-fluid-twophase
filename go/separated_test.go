package fluidtwophase

import (
	"math"
	"testing"
)

func replaySeparated[T Float](t *testing.T) {
	t.Helper()
	for _, tc := range []struct {
		name         string
		rows, errors int
		f            func([]T) (T, error)
	}{
		{"void_weighted_density", 49, 21, func(a []T) (T, error) {
			return withPhases(a, 1, func(p Phases[T]) (T, error) { return VoidWeightedDensity(a[0], p) })
		}},
		{"momentum_density", 144, 24, func(a []T) (T, error) {
			return withPhases(a, 2, func(p Phases[T]) (T, error) { return MomentumDensity(a[0], a[1], p) })
		}},
		{"hydrostatic_gradient", 168, 28, func(a []T) (T, error) {
			return withPhases(a, 1, func(p Phases[T]) (T, error) { return HydrostaticGradient(a[0], p, a[5], a[6]) })
		}},
		{"gas_velocity", 147, 27, func(a []T) (T, error) {
			return withPhases(a, 2, func(p Phases[T]) (T, error) { return GasVelocity(a[0], a[1], p, a[6]) })
		}},
		{"liquid_velocity", 147, 27, func(a []T) (T, error) {
			return withPhases(a, 2, func(p Phases[T]) (T, error) { return LiquidVelocity(a[0], a[1], p, a[6]) })
		}},
	} {
		r := replay(t, tc.name, tc.f)
		checkTest(t, r.rows == tc.rows && r.errorRows == tc.errors, "%s: %+v", tc.name, r)
	}
}

func accelerationProperties[T Float](t *testing.T) {
	t.Helper()
	p, err := NewPhases[T](1000, 1, 1e-3, 1e-5)
	if err != nil {
		t.Fatal(err)
	}
	y, e1 := AccelerationPressureChange(100, T(0.2), T(0.4), p, T(0.7), T(0.8), p)
	reverse, e2 := AccelerationPressureChange(100, T(0.7), T(0.8), p, T(0.2), T(0.4), p)
	zero, e3 := AccelerationPressureChange(100, T(0.2), T(0.4), p, T(0.2), T(0.4), p)
	checkTest(t, firstErr(e1, e2, e3) == nil && y == -reverse && zero == 0 && y > 0, "reversal: %g %g %g", y, reverse, zero)
	for _, pair := range [][2]T{{T(0.1), T(0.6)}, {T(0.4), T(0.9)}} {
		in, e1 := HomogeneousVoidFraction(pair[0], p)
		out, e2 := HomogeneousVoidFraction(pair[1], p)
		separated, e3 := AccelerationPressureChange(300, pair[0], in, p, pair[1], out, p)
		homogeneous, e4 := HomogeneousAccelerationPressureChange(300, pair[0], p, pair[1], p)
		bound := 1e-9 * math.Max(1, math.Abs(float64(homogeneous)))
		if is32[T]() {
			// Rounding alpha near one amplifies the liquid term by 1/(1-alpha).
			bound = 16 * eps[T]() * math.Abs(float64(homogeneous)) * (1/float64(1-in) + 1/float64(1-out))
		}
		checkTest(t, firstErr(e1, e2, e3, e4) == nil && within(math.Abs(float64(separated)-float64(homogeneous)), bound), "homogeneous: %g %g", separated, homogeneous)
	}
	// Pure-phase endpoints have an independent G^2*(1/rhoGas-1/rhoLiquid) result.
	end, err := HomogeneousAccelerationPressureChange(100, T(0), p, T(1), p)
	checkTest(t, err == nil && closeValue(end, T(10000)*(1/p.RhoGas()-1/p.RhoLiquid()), 4), "endpoints: %g %v", end, err)
}

func TestAccelerationPressureChangeHomogeneousAccelerationPressureChangeProperties(t *testing.T) {
	accelerationProperties[float64](t)
	accelerationProperties[float32](t)
}

func TestAccelerationPressureChangeOrderedErrors(t *testing.T) {
	p := waterSteam()
	names := []string{"mass_flux", "x_in", "alpha_in", "x_out", "alpha_out"}
	for i, name := range names {
		for _, bad := range []float64{-1, math.NaN(), math.Inf(1)} {
			a := [5]float64{100, 0.2, 0.4, 0.7, 0.8}
			for j := i; j < len(a); j++ {
				a[j] = bad
			}
			_, err := AccelerationPressureChange(a[0], a[1], a[2], p, a[3], a[4], p)
			checkTest(t, isError("InvalidInput:"+name, err), "%s: %v", name, err)
		}
	}
	for i, name := range []string{"mass_flux", "x_in", "x_out"} {
		a := [3]float64{100, 0.2, 0.7}
		for j := i; j < len(a); j++ {
			a[j] = -1
		}
		_, err := HomogeneousAccelerationPressureChange(a[0], a[1], p, a[2], p)
		checkTest(t, isError("InvalidInput:"+name, err), "%s: %v", name, err)
	}
	_, err := AccelerationPressureChange(0, 0.2, 0.5, p, 0.3, 0.5, p)
	checkTest(t, isError("InvalidInput:mass_flux", err), "zero flux: %v", err)
	_, err = AccelerationPressureChange(1, 0.2, 0, p, 0.3, 0.5, p)
	checkTest(t, isError("InvalidInput:alpha_in", err), "zero alpha: %v", err)
	_, err = AccelerationPressureChange(math.MaxFloat64, 0.2, 0.4, p, 0.7, 0.8, p)
	checkTest(t, isError("NoValue", err), "overflow: %v", err)
	_, err = HomogeneousAccelerationPressureChange(math.MaxFloat64, 0.2, p, 0.7, p)
	checkTest(t, isError("NoValue", err), "homogeneous overflow: %v", err)
}

func TestGasVelocityLiquidVelocityHydrostaticGradientReplayF64(t *testing.T) {
	replaySeparated[float64](t)
}

func TestGasVelocityLiquidVelocityHydrostaticGradientReplayF32(t *testing.T) {
	replaySeparated[float32](t)
}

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
