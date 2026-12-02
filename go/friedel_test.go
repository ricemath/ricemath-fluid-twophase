package fluidtwophase

import (
	"math"
	"testing"
)

// Given each fixture type, replay the three values.tsv Friedel functions.
func replayFriedel[T Float](t *testing.T, dimensionlessErrors int) {
	t.Helper()
	fs := []func([]T) (T, error){
		func(a []T) (T, error) {
			return withPhases(a, 1, func(p Phases[T]) (T, error) {
				return FriedelMultiplier(a[0], p, a[5], a[6], a[7], a[8], a[9], a[10])
			})
		},
		func(a []T) (T, error) { return TwoPhaseFroudeNumber(a[0], a[1], a[2], a[3]) },
		func(a []T) (T, error) { return TwoPhaseWeberNumber(a[0], a[1], a[2], a[3]) },
	}
	for i, tc := range []flowCase{{"friedel_multiplier", 585, 45}, {"two_phase_froude_number", 51, dimensionlessErrors}, {"two_phase_weber_number", 51, dimensionlessErrors}} {
		r := replay(t, tc.name, fs[i])
		checkTest(t, r.rows == tc.rows && r.errorRows == tc.errors, "%s: %+v", tc.name, r)
	}
}

func TestFriedelMultiplierReplayF64(t *testing.T) { replayFriedel[float64](t, 15) }
func TestFriedelMultiplierReplayF32(t *testing.T) { replayFriedel[float32](t, 17) }

func friedel(x float64, p Phases[float64]) float64 {
	y, err := FriedelMultiplier(x, p, 0.0589, 500, 0.05, 0.02, 0.025, 9.80665)
	if err != nil {
		return math.NaN() // Every comparison with NaN fails, so the calling test fails.
	}
	return y
}

func relative(t *testing.T, got, want float64) {
	t.Helper()
	checkTest(t, within(math.Abs(got-want), 8*eps[float64]()*math.Abs(want)), "got %g want %g", got, want)
}

// Given x = 0 and x = 1, FriedelMultiplier gives the single-phase limits.
func TestFriedelMultiplierSinglePhaseLimits(t *testing.T) {
	p := waterSteam()
	checkTest(t, math.Float64bits(friedel(0, p)) == math.Float64bits(1), "x=0: %g", friedel(0, p))
	relative(t, friedel(1, p), (p.RhoLiquid()/p.RhoGas())*(0.025/0.02))
}

// Given equal viscosities, the interaction term vanishes.
func TestFriedelMultiplierEqualViscositiesRemoveInteraction(t *testing.T) {
	p, _ := NewPhases(958.35, 0.5975, 2.82e-4, 2.82e-4)
	for _, x := range []float64{0.1, 0.5} {
		relative(t, friedel(x, p), (1-x)*(1-x)+x*x*(p.RhoLiquid()/p.RhoGas())*(0.025/0.02))
	}
}

// Given the textbook definitions, the two numbers match them and are 0 at zero flux.
func TestTwoPhaseFroudeNumberTwoPhaseWeberNumberDefinitions(t *testing.T) {
	const flux, density, diameter, g, sigma = 500.0, 50.0, 0.05, 9.80665, 0.0589
	fr, e1 := TwoPhaseFroudeNumber(flux, density, diameter, g)
	we, e2 := TwoPhaseWeberNumber(flux, density, diameter, sigma)
	checkTest(t, e1 == nil && e2 == nil, "errors %v %v", e1, e2)
	relative(t, fr, flux*flux/(g*diameter*density*density))
	relative(t, we, flux*flux*diameter/(sigma*density))
	z1, e3 := TwoPhaseFroudeNumber(0.0, density, diameter, g)
	z2, e4 := TwoPhaseWeberNumber(0.0, density, diameter, sigma)
	checkTest(t, e3 == nil && e4 == nil && z1 == 0 && z2 == 0, "zero flux: %g %g", z1, z2)
}

// Given rising quality up to 0.5, the multiplier rises.
func TestFriedelMultiplierRisesToHalfQuality(t *testing.T) {
	p := waterSteam()
	last := friedel(0, p)
	for _, x := range []float64{0.001, 0.01, 0.1, 0.3, 0.5} {
		next := friedel(x, p)
		checkTest(t, next > last, "x=%g: %g then %g", x, last, next)
		last = next
	}
}

// Given an invalid diameter or flux, the three functions name that input.
func TestFriedelMultiplierInvalidGeometryAndFlux(t *testing.T) {
	for _, tc := range []struct {
		flux, diameter float64
		name           string
	}{{500, 0, "diameter"}, {-1, 0.05, "mass_flux"}} {
		_, e1 := FriedelMultiplier(0.5, waterSteam(), 0.0589, tc.flux, tc.diameter, 0.02, 0.025, 9.80665)
		_, e2 := TwoPhaseFroudeNumber(tc.flux, 50, tc.diameter, 9.80665)
		_, e3 := TwoPhaseWeberNumber(tc.flux, 50, tc.diameter, 0.0589)
		for _, err := range []error{e1, e2, e3} {
			checkTest(t, isError("InvalidInput:"+tc.name, err), "%s: %v", tc.name, err)
		}
	}
}
