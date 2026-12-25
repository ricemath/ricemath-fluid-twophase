package fluidtwophase

import (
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

func TestEveryRustFunctionHasAGoFunction(t *testing.T) {
	ports := rustGoVoidPorts()
	names := regexp.MustCompile(`(?m)^pub fn ([a-z_0-9]+)`)
	seen := make(map[string]bool)
	pending := make(map[string]bool)
	for _, name := range pendingGo {
		pending[name] = true
	}
	seenPending := make(map[string]bool)
	for _, module := range strings.Fields("basic chisholm flow friedel gradient separated void_drift void_slip") {
		source := repoFile(t, "src/"+module+".rs")
		code, _, _ := strings.Cut(string(source), "#[cfg(test)]")
		for _, match := range names.FindAllStringSubmatch(code, -1) {
			name := match[1]
			if pending[name] {
				seenPending[name] = true
				continue
			}
			checkTest(t, ports[name] != nil, "Rust function %s has no Go port", name)
			seen[name] = true
		}
	}
	checkTest(t, len(seen) == 57 && len(ports) == len(seen), "Rust=%d Go=%d, expected 57", len(seen), len(ports))
	for name := range ports {
		checkTest(t, seen[name], "Go map has no Rust function: %s", name)
	}
	for _, name := range pendingGo {
		checkTest(t, ports[name] == nil, "pendingGo lists %s, which has a Go function: remove it from the list", name)
		checkTest(t, seenPending[name], "pendingGo lists %s, which is no longer in Rust", name)
	}
}

// pendingGo lists the Rust functions of the uncertain forms (`_u` and `_propagate`) that Go does not have yet.
// The Go row for uncertain numbers empties this list.
var pendingGo = []string{
	"martinelli_parameter_u", "martinelli_parameter_propagate",
	"chisholm_liquid_multiplier_u", "chisholm_liquid_multiplier_propagate",
	"chisholm_gas_multiplier_u", "chisholm_gas_multiplier_propagate",
	"lockhart_martinelli_gradient_u", "lockhart_martinelli_gradient_propagate",
	"drift_flux_quality_u", "drift_flux_quality_propagate",
	"total_superficial_velocity_u", "total_superficial_velocity_propagate",
	"superficial_gas_velocity_u", "superficial_gas_velocity_propagate",
	"superficial_liquid_velocity_u", "superficial_liquid_velocity_propagate",
	"equilibrium_quality_u", "equilibrium_quality_propagate",
	"slip_quality_u", "slip_quality_propagate",
	"slip_ratio_u", "slip_ratio_propagate",
	"friedel_multiplier_u", "friedel_multiplier_propagate",
	"two_phase_froude_number_u", "two_phase_froude_number_propagate",
	"two_phase_weber_number_u", "two_phase_weber_number_propagate",
	"friction_gradient_u", "friction_gradient_propagate",
	"muller_steinhagen_heck_gradient_u", "muller_steinhagen_heck_gradient_propagate",
	"gronnerud_multiplier_u", "gronnerud_multiplier_propagate",
	"gronnerud_gradient_u", "gronnerud_gradient_propagate",
	"void_weighted_density_u", "void_weighted_density_propagate",
	"momentum_density_u", "momentum_density_propagate",
	"acceleration_pressure_change_u", "acceleration_pressure_change_propagate",
	"homogeneous_acceleration_pressure_change_u", "homogeneous_acceleration_pressure_change_propagate",
	"hydrostatic_gradient_u", "hydrostatic_gradient_propagate",
	"gas_velocity_u", "gas_velocity_propagate",
	"liquid_velocity_u", "liquid_velocity_propagate",
	"drift_flux_void_fraction_u", "drift_flux_void_fraction_propagate",
	"zivi_void_fraction_u", "zivi_void_fraction_propagate",
	"chisholm_void_fraction_u", "chisholm_void_fraction_propagate",
	"smith_void_fraction_u", "smith_void_fraction_propagate",
	"armand_void_fraction_u", "armand_void_fraction_propagate",
	"lockhart_martinelli_void_fraction_u", "lockhart_martinelli_void_fraction_propagate",
	"fauske_void_fraction_u", "fauske_void_fraction_propagate",
	"huq_loth_void_fraction_u", "huq_loth_void_fraction_propagate",
	"baroczy_void_fraction_u", "baroczy_void_fraction_propagate",
	"rouhani_axelsson_void_fraction_u", "rouhani_axelsson_void_fraction_propagate",
	"gregory_scott_void_fraction_u", "gregory_scott_void_fraction_propagate",
	"nicklin_wilkes_davidson_void_fraction_u", "nicklin_wilkes_davidson_void_fraction_propagate",
	"dix_void_fraction_u", "dix_void_fraction_propagate",
	"rouhani_axelsson_2_void_fraction_u", "rouhani_axelsson_2_void_fraction_propagate",
}

func rustGoVoidPorts() map[string]any {
	return map[string]any{
		"slip_void_fraction_u": SlipVoidFractionU[float64], "slip_void_fraction_propagate": SlipVoidFractionPropagate[float64],
		"homogeneous_void_fraction_u": HomogeneousVoidFractionU[float64], "homogeneous_void_fraction_propagate": HomogeneousVoidFractionPropagate[float64],
		"homogeneous_density_u": HomogeneousDensityU[float64], "homogeneous_density_propagate": HomogeneousDensityPropagate[float64],
		"mcadams_viscosity_u": McadamsViscosityU[float64], "mcadams_viscosity_propagate": McadamsViscosityPropagate[float64],
		"lockhart_martinelli_xtt_u": LockhartMartinelliXttU[float64], "lockhart_martinelli_xtt_propagate": LockhartMartinelliXttPropagate[float64],
		"slip_void_fraction": SlipVoidFraction[float64], "homogeneous_void_fraction": HomogeneousVoidFraction[float64],
		"homogeneous_density": HomogeneousDensity[float64], "mcadams_viscosity": McadamsViscosity[float64],
		"lockhart_martinelli_xtt": LockhartMartinelliXtt[float64], "martinelli_parameter": MartinelliParameter[float64],
		"chisholm_liquid_multiplier": ChisholmLiquidMultiplier[float64], "chisholm_gas_multiplier": ChisholmGasMultiplier[float64],
		"lockhart_martinelli_gradient": LockhartMartinelliGradient[float64], "chisholm_b_coefficient": ChisholmBCoefficient[float64],
		"chisholm_b_multiplier": ChisholmBMultiplier[float64], "chisholm_b_gradient": ChisholmBGradient[float64],
		"drift_flux_quality": DriftFluxQuality[float64], "total_superficial_velocity": TotalSuperficialVelocity[float64],
		"superficial_gas_velocity": SuperficialGasVelocity[float64], "superficial_liquid_velocity": SuperficialLiquidVelocity[float64],
		"equilibrium_quality": EquilibriumQuality[float64], "slip_quality": SlipQuality[float64],
		"slip_ratio": SlipRatio[float64], "friedel_multiplier": FriedelMultiplier[float64],
		"two_phase_froude_number": TwoPhaseFroudeNumber[float64], "two_phase_weber_number": TwoPhaseWeberNumber[float64],
		"friction_gradient": FrictionGradient[float64], "muller_steinhagen_heck_gradient": MullerSteinhagenHeckGradient[float64],
		"gronnerud_multiplier": GronnerudMultiplier[float64], "gronnerud_gradient": GronnerudGradient[float64],
		"void_weighted_density": VoidWeightedDensity[float64], "momentum_density": MomentumDensity[float64],
		"acceleration_pressure_change": AccelerationPressureChange[float64], "homogeneous_acceleration_pressure_change": HomogeneousAccelerationPressureChange[float64],
		"hydrostatic_gradient": HydrostaticGradient[float64], "gas_velocity": GasVelocity[float64],
		"liquid_velocity": LiquidVelocity[float64], "drift_flux_void_fraction": DriftFluxVoidFraction[float64],
		"rouhani_axelsson_void_fraction": RouhaniAxelssonVoidFraction[float64], "gregory_scott_void_fraction": GregoryScottVoidFraction[float64],
		"nicklin_wilkes_davidson_void_fraction": NicklinWilkesDavidsonVoidFraction[float64], "dix_void_fraction": DixVoidFraction[float64],
		"rouhani_axelsson_2_void_fraction": RouhaniAxelsson2VoidFraction[float64], "zivi_void_fraction": ZiviVoidFraction[float64],
		"chisholm_void_fraction": ChisholmVoidFraction[float64], "smith_void_fraction": SmithVoidFraction[float64],
		"armand_void_fraction": ArmandVoidFraction[float64], "lockhart_martinelli_void_fraction": LockhartMartinelliVoidFraction[float64],
		"fauske_void_fraction": FauskeVoidFraction[float64], "huq_loth_void_fraction": HuqLothVoidFraction[float64],
		"baroczy_void_fraction": BaroczyVoidFraction[float64],
	}
}
