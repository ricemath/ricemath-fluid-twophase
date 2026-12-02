package fluidtwophase

import (
	"math"
	"os"
	"regexp"
	"strings"
	"testing"
)

func slipCalls[T Float]() map[string]func(T, Phases[T]) (T, error) {
	return map[string]func(T, Phases[T]) (T, error){
		"zivi_void_fraction": ZiviVoidFraction[T], "chisholm_void_fraction": ChisholmVoidFraction[T],
		"smith_void_fraction": SmithVoidFraction[T], "armand_void_fraction": ArmandVoidFraction[T],
		"lockhart_martinelli_void_fraction": LockhartMartinelliVoidFraction[T], "fauske_void_fraction": FauskeVoidFraction[T],
		"huq_loth_void_fraction": HuqLothVoidFraction[T], "baroczy_void_fraction": BaroczyVoidFraction[T],
	}
}

func replaySlipVoid[T Float](t *testing.T, file string) {
	t.Helper()
	extra := make(map[string]func(T, Phases[T], []T) (T, error))
	for name, f := range slipCalls[T]() {
		if name == "fauske_void_fraction" || name == "huq_loth_void_fraction" || name == "baroczy_void_fraction" {
			extra[name] = func(x T, p Phases[T], _ []T) (T, error) { return f(x, p) }
		} else {
			r := replayQuality(t, name, f)
			checkTest(t, r.rows == 81 && r.errorRows == 21, "%s counts: %+v", name, r)
		}
	}
	replayVoidData(t, file, extra, map[string][2]int{"fauske_void_fraction": {35, 3}, "huq_loth_void_fraction": {35, 3}, "baroczy_void_fraction": {35, 3}})
}

func TestArmandVoidFractionBaroczyVoidFractionChisholmVoidFractionFauskeVoidFractionHuqLothVoidFractionReplay(t *testing.T) {
	replaySlipVoid[float64](t, "void_slip_2.tsv")
	replaySlipVoid[float32](t, "void_slip_2_f32.tsv")
}

func slipProperties[T Float](t *testing.T) {
	t.Helper()
	p := basicPhases[T](t, 958.35, 0.5975, 2.82e-4, 1.227e-5)
	for name, f := range slipCalls[T]() {
		previous := T(0)
		for _, quality := range []float64{0, 1e-30, 1e-9, 0.01, 0.3, 0.5, 0.9, 0.999, 1} {
			x := T(quality)
			y, err := f(x, p)
			checkTest(t, err == nil && y >= 0 && y <= 1, "%s x=%g range: %g %v", name, x, y, err)
			end := T(1)
			if name == "armand_void_fraction" {
				end = T(0.833)
			}
			checkTest(t, (x != 0 || y == 0) && (x != 1 || y == end), "%s endpoint x=%g: %g", name, x, y)
			if name == "fauske_void_fraction" || name == "baroczy_void_fraction" {
				checkTest(t, y >= previous, "%s monotonic x=%g: %g after %g", name, x, y, previous)
			}
			previous = y
			h, e := HomogeneousVoidFraction(x, p)
			checkTest(t, e == nil, "homogeneous: %v", e)
			switch name {
			case "zivi_void_fraction", "chisholm_void_fraction", "smith_void_fraction", "armand_void_fraction":
				checkTest(t, y <= h+4*epsilon[T](), "%s homogeneous bound x=%g: %g > %g", name, x, y, h)
			}
			if name == "armand_void_fraction" {
				checkTest(t, closeValue(y, T(0.833)*h, 4), "Armand factor: %g", y)
			}
			if name == "zivi_void_fraction" || name == "fauske_void_fraction" {
				slip := cbrt(p.RhoLiquid() / p.RhoGas())
				if name == "fauske_void_fraction" {
					slip = sqrt(p.RhoLiquid() / p.RhoGas())
				}
				want, e := SlipVoidFraction(x, p, slip)
				checkTest(t, e == nil && y == want, "%s slip identity: %g %g %v", name, y, want, e)
			}
		}
		for _, bad := range []float64{-0.1, 1.1, math.NaN(), math.Inf(1), math.Inf(-1)} {
			_, err := f(T(bad), p)
			checkTest(t, isError("InvalidInput:x", err), "%s bad quality: %v", name, err)
		}
	}
}

func TestZiviVoidFractionSmithVoidFractionArmandVoidFractionFauskeVoidFractionProperties(t *testing.T) {
	slipProperties[float64](t)
	slipProperties[float32](t)
	tiny, err := SmithVoidFraction(1e-300, waterSteam())
	checkTest(t, err == nil && isFinite(tiny) && tiny > 0, "Smith tiny quality: %g %v", tiny, err)
}

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := rustGoVoidPorts()
	names := regexp.MustCompile(`(?m)^pub fn ([a-z_0-9]+)`)
	seen := make(map[string]bool)
	readers := []func() ([]byte, error){
		func() ([]byte, error) { return os.ReadFile("../src/basic.rs") },
		func() ([]byte, error) { return os.ReadFile("../src/chisholm.rs") },
		func() ([]byte, error) { return os.ReadFile("../src/flow.rs") },
		func() ([]byte, error) { return os.ReadFile("../src/friedel.rs") },
		func() ([]byte, error) { return os.ReadFile("../src/gradient.rs") },
		func() ([]byte, error) { return os.ReadFile("../src/separated.rs") },
		func() ([]byte, error) { return os.ReadFile("../src/void_drift.rs") },
		func() ([]byte, error) { return os.ReadFile("../src/void_slip.rs") },
	}
	for _, read := range readers {
		source, err := read()
		if err != nil {
			t.Fatal(err)
		}
		code, _, _ := strings.Cut(string(source), "#[cfg(test)]")
		for _, match := range names.FindAllStringSubmatch(code, -1) {
			name := match[1]
			checkTest(t, ports[name] != nil, "Rust function %s has no Go port", name)
			seen[name] = true
		}
	}
	checkTest(t, len(seen) == 47 && len(ports) == len(seen), "Rust=%d Go=%d, expected 47", len(seen), len(ports))
	for name := range ports {
		checkTest(t, seen[name], "Go map has no Rust function: %s", name)
	}
}

func rustGoVoidPorts() map[string]any {
	return map[string]any{
		"slip_void_fraction":                       SlipVoidFraction[float64],
		"homogeneous_void_fraction":                HomogeneousVoidFraction[float64],
		"homogeneous_density":                      HomogeneousDensity[float64],
		"mcadams_viscosity":                        McadamsViscosity[float64],
		"lockhart_martinelli_xtt":                  LockhartMartinelliXtt[float64],
		"martinelli_parameter":                     MartinelliParameter[float64],
		"chisholm_liquid_multiplier":               ChisholmLiquidMultiplier[float64],
		"chisholm_gas_multiplier":                  ChisholmGasMultiplier[float64],
		"lockhart_martinelli_gradient":             LockhartMartinelliGradient[float64],
		"chisholm_b_coefficient":                   ChisholmBCoefficient[float64],
		"chisholm_b_multiplier":                    ChisholmBMultiplier[float64],
		"chisholm_b_gradient":                      ChisholmBGradient[float64],
		"drift_flux_quality":                       DriftFluxQuality[float64],
		"total_superficial_velocity":               TotalSuperficialVelocity[float64],
		"superficial_gas_velocity":                 SuperficialGasVelocity[float64],
		"superficial_liquid_velocity":              SuperficialLiquidVelocity[float64],
		"equilibrium_quality":                      EquilibriumQuality[float64],
		"slip_quality":                             SlipQuality[float64],
		"slip_ratio":                               SlipRatio[float64],
		"friedel_multiplier":                       FriedelMultiplier[float64],
		"two_phase_froude_number":                  TwoPhaseFroudeNumber[float64],
		"two_phase_weber_number":                   TwoPhaseWeberNumber[float64],
		"friction_gradient":                        FrictionGradient[float64],
		"muller_steinhagen_heck_gradient":          MullerSteinhagenHeckGradient[float64],
		"gronnerud_multiplier":                     GronnerudMultiplier[float64],
		"gronnerud_gradient":                       GronnerudGradient[float64],
		"void_weighted_density":                    VoidWeightedDensity[float64],
		"momentum_density":                         MomentumDensity[float64],
		"acceleration_pressure_change":             AccelerationPressureChange[float64],
		"homogeneous_acceleration_pressure_change": HomogeneousAccelerationPressureChange[float64],
		"hydrostatic_gradient":                     HydrostaticGradient[float64],
		"gas_velocity":                             GasVelocity[float64],
		"liquid_velocity":                          LiquidVelocity[float64],
		"drift_flux_void_fraction":                 DriftFluxVoidFraction[float64],
		"rouhani_axelsson_void_fraction":           RouhaniAxelssonVoidFraction[float64],
		"gregory_scott_void_fraction":              GregoryScottVoidFraction[float64],
		"nicklin_wilkes_davidson_void_fraction":    NicklinWilkesDavidsonVoidFraction[float64],
		"dix_void_fraction":                        DixVoidFraction[float64],
		"rouhani_axelsson_2_void_fraction":         RouhaniAxelsson2VoidFraction[float64],
		"zivi_void_fraction":                       ZiviVoidFraction[float64],
		"chisholm_void_fraction":                   ChisholmVoidFraction[float64],
		"smith_void_fraction":                      SmithVoidFraction[float64],
		"armand_void_fraction":                     ArmandVoidFraction[float64],
		"lockhart_martinelli_void_fraction":        LockhartMartinelliVoidFraction[float64],
		"fauske_void_fraction":                     FauskeVoidFraction[float64],
		"huq_loth_void_fraction":                   HuqLothVoidFraction[float64],
		"baroczy_void_fraction":                    BaroczyVoidFraction[float64],
	}
}
