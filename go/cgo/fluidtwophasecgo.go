//go:build cgo

package fluidtwophasecgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_fluid_twophase_capi.a -ldl -lpthread -lm
#include "ricemath_fluidtwophase.h"
*/
import "C"

import (
	"fmt"
	"strings"

	pure "github.com/ricemath/ricemath-fluid-twophase-rust/go"
)

// statusError copies caller-owned detail strings before the call storage expires.
func statusError(code C.int32_t, detail *C.rm_fluidtwophase_error_detail, names string) error {
	if code == C.RM_FLUIDTWOPHASE_OK {
		return nil
	}
	reason := C.GoString(&detail.reason[0])
	switch int(code) & 255 {
	case C.RM_FLUIDTWOPHASE_INVALID_INPUT:
		name := C.GoString(&detail.field[0])
		if name == "" {
			position := int(code)/256 - 1
			inputs := strings.Fields(names)
			if position >= 0 && position < len(inputs) {
				name = inputs[position]
			}
		}
		return &pure.InvalidInputError{Name: name, Reason: reason}
	case C.RM_FLUIDTWOPHASE_NO_VALUE:
		return &pure.NoValueError{Reason: reason}
	default:
		return fmt.Errorf("fluidtwophasecgo: status %s (%d): %s", C.GoString(C.rm_fluidtwophase_error_kind_name(code)), int32(code), reason)
	}
}

// result gives every C call separate output and error-detail storage.
func result[T pure.Float, V pure.Float](names string, call func(*V, *C.rm_fluidtwophase_error_detail) C.int32_t) (T, error) {
	var out V
	var detail C.rm_fluidtwophase_error_detail
	code := call(&out, &detail)
	return T(out), statusError(code, &detail, names)
}

func phases64(p pure.Phases[float64]) *C.rm_fluidtwophase_phases {
	return &C.rm_fluidtwophase_phases{rho_liquid: C.double(p.RhoLiquid()), rho_gas: C.double(p.RhoGas()), mu_liquid: C.double(p.MuLiquid()), mu_gas: C.double(p.MuGas())}
}

func phases32(p pure.Phases[float32]) *C.rm_fluidtwophase_phases_f32 {
	return &C.rm_fluidtwophase_phases_f32{rho_liquid: C.float(p.RhoLiquid()), rho_gas: C.float(p.RhoGas()), mu_liquid: C.float(p.MuLiquid()), mu_gas: C.float(p.MuGas())}
}

// NewPhases validates phase properties through the C library.
func NewPhases(rhoLiquid, rhoGas, muLiquid, muGas float64) (pure.Phases[float64], error) {
	var out C.rm_fluidtwophase_phases
	var detail C.rm_fluidtwophase_error_detail
	code := C.rm_fluidtwophase_phases_new(C.double(rhoLiquid), C.double(rhoGas), C.double(muLiquid), C.double(muGas), &out, &detail)
	if err := statusError(code, &detail, "rho_liquid rho_gas mu_liquid mu_gas"); err != nil {
		return pure.Phases[float64]{}, err
	}
	return pure.NewPhases(float64(out.rho_liquid), float64(out.rho_gas), float64(out.mu_liquid), float64(out.mu_gas))
}

// HomogeneousVoidFraction calls the Rust homogeneous_void_fraction function through C (float64).
func HomogeneousVoidFraction(x float64, phases pure.Phases[float64]) (float64, error) {
	return result[float64]("x phases", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_homogeneous_void_fraction(C.double(x), phases64(phases), out, detail)
	})
}

// HomogeneousDensity calls the Rust homogeneous_density function through C (float64).
func HomogeneousDensity(x float64, phases pure.Phases[float64]) (float64, error) {
	return result[float64]("x phases", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_homogeneous_density(C.double(x), phases64(phases), out, detail)
	})
}

// McadamsViscosity calls the Rust mcadams_viscosity function through C (float64).
func McadamsViscosity(x float64, phases pure.Phases[float64]) (float64, error) {
	return result[float64]("x phases", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_mcadams_viscosity(C.double(x), phases64(phases), out, detail)
	})
}

// LockhartMartinelliXtt calls the Rust lockhart_martinelli_xtt function through C (float64).
func LockhartMartinelliXtt(x float64, phases pure.Phases[float64]) (float64, error) {
	return result[float64]("x phases", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_lockhart_martinelli_xtt(C.double(x), phases64(phases), out, detail)
	})
}

// SlipVoidFraction calls the Rust slip_void_fraction function through C (float64).
func SlipVoidFraction(x float64, phases pure.Phases[float64], slip float64) (float64, error) {
	return result[float64]("x phases slip", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_slip_void_fraction(C.double(x), phases64(phases), C.double(slip), out, detail)
	})
}

// ZiviVoidFraction calls the Rust zivi_void_fraction function through C (float64).
func ZiviVoidFraction(x float64, phases pure.Phases[float64]) (float64, error) {
	return result[float64]("x phases", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_zivi_void_fraction(C.double(x), phases64(phases), out, detail)
	})
}

// ChisholmVoidFraction calls the Rust chisholm_void_fraction function through C (float64).
func ChisholmVoidFraction(x float64, phases pure.Phases[float64]) (float64, error) {
	return result[float64]("x phases", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_chisholm_void_fraction(C.double(x), phases64(phases), out, detail)
	})
}

// SmithVoidFraction calls the Rust smith_void_fraction function through C (float64).
func SmithVoidFraction(x float64, phases pure.Phases[float64]) (float64, error) {
	return result[float64]("x phases", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_smith_void_fraction(C.double(x), phases64(phases), out, detail)
	})
}

// ArmandVoidFraction calls the Rust armand_void_fraction function through C (float64).
func ArmandVoidFraction(x float64, phases pure.Phases[float64]) (float64, error) {
	return result[float64]("x phases", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_armand_void_fraction(C.double(x), phases64(phases), out, detail)
	})
}

// LockhartMartinelliVoidFraction calls the Rust lockhart_martinelli_void_fraction function through C (float64).
func LockhartMartinelliVoidFraction(x float64, phases pure.Phases[float64]) (float64, error) {
	return result[float64]("x phases", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_lockhart_martinelli_void_fraction(C.double(x), phases64(phases), out, detail)
	})
}

// MartinelliParameter calls the Rust martinelli_parameter function through C (float64).
func MartinelliParameter(dpLiquid, dpGas float64) (float64, error) {
	return result[float64]("dp_liquid dp_gas", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_martinelli_parameter(C.double(dpLiquid), C.double(dpGas), out, detail)
	})
}

// ChisholmLiquidMultiplier calls the Rust chisholm_liquid_multiplier function through C (float64).
func ChisholmLiquidMultiplier(martinelli, c float64) (float64, error) {
	return result[float64]("martinelli c", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_chisholm_liquid_multiplier(C.double(martinelli), C.double(c), out, detail)
	})
}

// ChisholmGasMultiplier calls the Rust chisholm_gas_multiplier function through C (float64).
func ChisholmGasMultiplier(martinelli, c float64) (float64, error) {
	return result[float64]("martinelli c", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_chisholm_gas_multiplier(C.double(martinelli), C.double(c), out, detail)
	})
}

// LockhartMartinelliGradient calls the Rust lockhart_martinelli_gradient function through C (float64).
func LockhartMartinelliGradient(dpLiquid, dpGas, c float64) (float64, error) {
	return result[float64]("dp_liquid dp_gas c", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_lockhart_martinelli_gradient(C.double(dpLiquid), C.double(dpGas), C.double(c), out, detail)
	})
}

// EquilibriumQuality calls the Rust equilibrium_quality function through C (float64).
func EquilibriumQuality(enthalpy, hLiquid, hGas float64) (float64, error) {
	return result[float64]("enthalpy h_liquid h_gas", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_equilibrium_quality(C.double(enthalpy), C.double(hLiquid), C.double(hGas), out, detail)
	})
}

// TwoPhaseFroudeNumber calls the Rust two_phase_froude_number function through C (float64).
func TwoPhaseFroudeNumber(massFlux, density, diameter, g float64) (float64, error) {
	return result[float64]("mass_flux density diameter g", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_two_phase_froude_number(C.double(massFlux), C.double(density), C.double(diameter), C.double(g), out, detail)
	})
}

// TwoPhaseWeberNumber calls the Rust two_phase_weber_number function through C (float64).
func TwoPhaseWeberNumber(massFlux, density, diameter, sigma float64) (float64, error) {
	return result[float64]("mass_flux density diameter sigma", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_two_phase_weber_number(C.double(massFlux), C.double(density), C.double(diameter), C.double(sigma), out, detail)
	})
}

// FrictionGradient calls the Rust friction_gradient function through C (float64).
func FrictionGradient(darcyF, massFlux, diameter, density float64) (float64, error) {
	return result[float64]("darcy_f mass_flux diameter density", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_friction_gradient(C.double(darcyF), C.double(massFlux), C.double(diameter), C.double(density), out, detail)
	})
}

// MullerSteinhagenHeckGradient calls the Rust muller_steinhagen_heck_gradient function through C (float64).
func MullerSteinhagenHeckGradient(x, dpLiquidOnly, dpGasOnly float64) (float64, error) {
	return result[float64]("x dp_liquid_only dp_gas_only", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_muller_steinhagen_heck_gradient(C.double(x), C.double(dpLiquidOnly), C.double(dpGasOnly), out, detail)
	})
}

// SuperficialGasVelocity calls the Rust superficial_gas_velocity function through C (float64).
func SuperficialGasVelocity(x float64, phases pure.Phases[float64], massFlux float64) (float64, error) {
	return result[float64]("x phases mass_flux", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_superficial_gas_velocity(C.double(x), phases64(phases), C.double(massFlux), out, detail)
	})
}

// SuperficialLiquidVelocity calls the Rust superficial_liquid_velocity function through C (float64).
func SuperficialLiquidVelocity(x float64, phases pure.Phases[float64], massFlux float64) (float64, error) {
	return result[float64]("x phases mass_flux", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_superficial_liquid_velocity(C.double(x), phases64(phases), C.double(massFlux), out, detail)
	})
}

// SlipQuality calls the Rust slip_quality function through C (float64).
func SlipQuality(alpha float64, phases pure.Phases[float64], slip float64) (float64, error) {
	return result[float64]("alpha phases slip", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_slip_quality(C.double(alpha), phases64(phases), C.double(slip), out, detail)
	})
}

// SlipRatio calls the Rust slip_ratio function through C (float64).
func SlipRatio(x, alpha float64, phases pure.Phases[float64]) (float64, error) {
	return result[float64]("x alpha phases", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_slip_ratio(C.double(x), C.double(alpha), phases64(phases), out, detail)
	})
}

// FriedelMultiplier calls the Rust friedel_multiplier function through C (float64).
func FriedelMultiplier(x float64, phases pure.Phases[float64], sigma, massFlux, diameter, fLiquidOnly, fGasOnly, g float64) (float64, error) {
	return result[float64]("x phases sigma mass_flux diameter f_liquid_only f_gas_only g", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_friedel_multiplier(C.double(x), phases64(phases), C.double(sigma), C.double(massFlux), C.double(diameter), C.double(fLiquidOnly), C.double(fGasOnly), C.double(g), out, detail)
	})
}

// VoidWeightedDensity calls the Rust void_weighted_density function through C (float64).
func VoidWeightedDensity(alpha float64, phases pure.Phases[float64]) (float64, error) {
	return result[float64]("alpha phases", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_void_weighted_density(C.double(alpha), phases64(phases), out, detail)
	})
}

// MomentumDensity calls the Rust momentum_density function through C (float64).
func MomentumDensity(x, alpha float64, phases pure.Phases[float64]) (float64, error) {
	return result[float64]("x alpha phases", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_momentum_density(C.double(x), C.double(alpha), phases64(phases), out, detail)
	})
}

// HydrostaticGradient calls the Rust hydrostatic_gradient function through C (float64).
func HydrostaticGradient(alpha float64, phases pure.Phases[float64], g, sinAngle float64) (float64, error) {
	return result[float64]("alpha phases g sin_angle", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_hydrostatic_gradient(C.double(alpha), phases64(phases), C.double(g), C.double(sinAngle), out, detail)
	})
}

// GasVelocity calls the Rust gas_velocity function through C (float64).
func GasVelocity(x, alpha float64, phases pure.Phases[float64], massFlux float64) (float64, error) {
	return result[float64]("x alpha phases mass_flux", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_gas_velocity(C.double(x), C.double(alpha), phases64(phases), C.double(massFlux), out, detail)
	})
}

// LiquidVelocity calls the Rust liquid_velocity function through C (float64).
func LiquidVelocity(x, alpha float64, phases pure.Phases[float64], massFlux float64) (float64, error) {
	return result[float64]("x alpha phases mass_flux", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_liquid_velocity(C.double(x), C.double(alpha), phases64(phases), C.double(massFlux), out, detail)
	})
}

// DriftFluxVoidFraction calls the Rust drift_flux_void_fraction function through C (float64).
func DriftFluxVoidFraction(x float64, phases pure.Phases[float64], massFlux, c0, driftVelocity float64) (float64, error) {
	return result[float64]("x phases mass_flux c0 drift_velocity", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_drift_flux_void_fraction(C.double(x), phases64(phases), C.double(massFlux), C.double(c0), C.double(driftVelocity), out, detail)
	})
}

// RouhaniAxelssonVoidFraction calls the Rust rouhani_axelsson_void_fraction function through C (float64).
func RouhaniAxelssonVoidFraction(x float64, phases pure.Phases[float64], sigma, massFlux, g float64) (float64, error) {
	return result[float64]("x phases sigma mass_flux g", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_rouhani_axelsson_void_fraction(C.double(x), phases64(phases), C.double(sigma), C.double(massFlux), C.double(g), out, detail)
	})
}

// NewPhasesF32 validates phase properties through the C library.
func NewPhasesF32(rhoLiquid, rhoGas, muLiquid, muGas float32) (pure.Phases[float32], error) {
	var out C.rm_fluidtwophase_phases_f32
	var detail C.rm_fluidtwophase_error_detail
	code := C.rm_fluidtwophase_phases_new_f32(C.float(rhoLiquid), C.float(rhoGas), C.float(muLiquid), C.float(muGas), &out, &detail)
	if err := statusError(code, &detail, "rho_liquid rho_gas mu_liquid mu_gas"); err != nil {
		return pure.Phases[float32]{}, err
	}
	return pure.NewPhases(float32(out.rho_liquid), float32(out.rho_gas), float32(out.mu_liquid), float32(out.mu_gas))
}

// HomogeneousVoidFractionF32 calls the Rust homogeneous_void_fraction function through C (float32).
func HomogeneousVoidFractionF32(x float32, phases pure.Phases[float32]) (float32, error) {
	return result[float32]("x phases", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_homogeneous_void_fraction_f32(C.float(x), phases32(phases), out, detail)
	})
}

// HomogeneousDensityF32 calls the Rust homogeneous_density function through C (float32).
func HomogeneousDensityF32(x float32, phases pure.Phases[float32]) (float32, error) {
	return result[float32]("x phases", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_homogeneous_density_f32(C.float(x), phases32(phases), out, detail)
	})
}

// McadamsViscosityF32 calls the Rust mcadams_viscosity function through C (float32).
func McadamsViscosityF32(x float32, phases pure.Phases[float32]) (float32, error) {
	return result[float32]("x phases", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_mcadams_viscosity_f32(C.float(x), phases32(phases), out, detail)
	})
}

// LockhartMartinelliXttF32 calls the Rust lockhart_martinelli_xtt function through C (float32).
func LockhartMartinelliXttF32(x float32, phases pure.Phases[float32]) (float32, error) {
	return result[float32]("x phases", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_lockhart_martinelli_xtt_f32(C.float(x), phases32(phases), out, detail)
	})
}

// SlipVoidFractionF32 calls the Rust slip_void_fraction function through C (float32).
func SlipVoidFractionF32(x float32, phases pure.Phases[float32], slip float32) (float32, error) {
	return result[float32]("x phases slip", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_slip_void_fraction_f32(C.float(x), phases32(phases), C.float(slip), out, detail)
	})
}

// ZiviVoidFractionF32 calls the Rust zivi_void_fraction function through C (float32).
func ZiviVoidFractionF32(x float32, phases pure.Phases[float32]) (float32, error) {
	return result[float32]("x phases", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_zivi_void_fraction_f32(C.float(x), phases32(phases), out, detail)
	})
}

// ChisholmVoidFractionF32 calls the Rust chisholm_void_fraction function through C (float32).
func ChisholmVoidFractionF32(x float32, phases pure.Phases[float32]) (float32, error) {
	return result[float32]("x phases", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_chisholm_void_fraction_f32(C.float(x), phases32(phases), out, detail)
	})
}

// SmithVoidFractionF32 calls the Rust smith_void_fraction function through C (float32).
func SmithVoidFractionF32(x float32, phases pure.Phases[float32]) (float32, error) {
	return result[float32]("x phases", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_smith_void_fraction_f32(C.float(x), phases32(phases), out, detail)
	})
}

// ArmandVoidFractionF32 calls the Rust armand_void_fraction function through C (float32).
func ArmandVoidFractionF32(x float32, phases pure.Phases[float32]) (float32, error) {
	return result[float32]("x phases", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_armand_void_fraction_f32(C.float(x), phases32(phases), out, detail)
	})
}

// LockhartMartinelliVoidFractionF32 calls the Rust lockhart_martinelli_void_fraction function through C (float32).
func LockhartMartinelliVoidFractionF32(x float32, phases pure.Phases[float32]) (float32, error) {
	return result[float32]("x phases", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_lockhart_martinelli_void_fraction_f32(C.float(x), phases32(phases), out, detail)
	})
}

// MartinelliParameterF32 calls the Rust martinelli_parameter function through C (float32).
func MartinelliParameterF32(dpLiquid, dpGas float32) (float32, error) {
	return result[float32]("dp_liquid dp_gas", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_martinelli_parameter_f32(C.float(dpLiquid), C.float(dpGas), out, detail)
	})
}

// ChisholmLiquidMultiplierF32 calls the Rust chisholm_liquid_multiplier function through C (float32).
func ChisholmLiquidMultiplierF32(martinelli, c float32) (float32, error) {
	return result[float32]("martinelli c", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_chisholm_liquid_multiplier_f32(C.float(martinelli), C.float(c), out, detail)
	})
}

// ChisholmGasMultiplierF32 calls the Rust chisholm_gas_multiplier function through C (float32).
func ChisholmGasMultiplierF32(martinelli, c float32) (float32, error) {
	return result[float32]("martinelli c", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_chisholm_gas_multiplier_f32(C.float(martinelli), C.float(c), out, detail)
	})
}

// LockhartMartinelliGradientF32 calls the Rust lockhart_martinelli_gradient function through C (float32).
func LockhartMartinelliGradientF32(dpLiquid, dpGas, c float32) (float32, error) {
	return result[float32]("dp_liquid dp_gas c", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_lockhart_martinelli_gradient_f32(C.float(dpLiquid), C.float(dpGas), C.float(c), out, detail)
	})
}

// EquilibriumQualityF32 calls the Rust equilibrium_quality function through C (float32).
func EquilibriumQualityF32(enthalpy, hLiquid, hGas float32) (float32, error) {
	return result[float32]("enthalpy h_liquid h_gas", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_equilibrium_quality_f32(C.float(enthalpy), C.float(hLiquid), C.float(hGas), out, detail)
	})
}

// TwoPhaseFroudeNumberF32 calls the Rust two_phase_froude_number function through C (float32).
func TwoPhaseFroudeNumberF32(massFlux, density, diameter, g float32) (float32, error) {
	return result[float32]("mass_flux density diameter g", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_two_phase_froude_number_f32(C.float(massFlux), C.float(density), C.float(diameter), C.float(g), out, detail)
	})
}

// TwoPhaseWeberNumberF32 calls the Rust two_phase_weber_number function through C (float32).
func TwoPhaseWeberNumberF32(massFlux, density, diameter, sigma float32) (float32, error) {
	return result[float32]("mass_flux density diameter sigma", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_two_phase_weber_number_f32(C.float(massFlux), C.float(density), C.float(diameter), C.float(sigma), out, detail)
	})
}

// FrictionGradientF32 calls the Rust friction_gradient function through C (float32).
func FrictionGradientF32(darcyF, massFlux, diameter, density float32) (float32, error) {
	return result[float32]("darcy_f mass_flux diameter density", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_friction_gradient_f32(C.float(darcyF), C.float(massFlux), C.float(diameter), C.float(density), out, detail)
	})
}

// MullerSteinhagenHeckGradientF32 calls the Rust muller_steinhagen_heck_gradient function through C (float32).
func MullerSteinhagenHeckGradientF32(x, dpLiquidOnly, dpGasOnly float32) (float32, error) {
	return result[float32]("x dp_liquid_only dp_gas_only", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_muller_steinhagen_heck_gradient_f32(C.float(x), C.float(dpLiquidOnly), C.float(dpGasOnly), out, detail)
	})
}

// SuperficialGasVelocityF32 calls the Rust superficial_gas_velocity function through C (float32).
func SuperficialGasVelocityF32(x float32, phases pure.Phases[float32], massFlux float32) (float32, error) {
	return result[float32]("x phases mass_flux", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_superficial_gas_velocity_f32(C.float(x), phases32(phases), C.float(massFlux), out, detail)
	})
}

// SuperficialLiquidVelocityF32 calls the Rust superficial_liquid_velocity function through C (float32).
func SuperficialLiquidVelocityF32(x float32, phases pure.Phases[float32], massFlux float32) (float32, error) {
	return result[float32]("x phases mass_flux", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_superficial_liquid_velocity_f32(C.float(x), phases32(phases), C.float(massFlux), out, detail)
	})
}

// SlipQualityF32 calls the Rust slip_quality function through C (float32).
func SlipQualityF32(alpha float32, phases pure.Phases[float32], slip float32) (float32, error) {
	return result[float32]("alpha phases slip", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_slip_quality_f32(C.float(alpha), phases32(phases), C.float(slip), out, detail)
	})
}

// SlipRatioF32 calls the Rust slip_ratio function through C (float32).
func SlipRatioF32(x, alpha float32, phases pure.Phases[float32]) (float32, error) {
	return result[float32]("x alpha phases", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_slip_ratio_f32(C.float(x), C.float(alpha), phases32(phases), out, detail)
	})
}

// FriedelMultiplierF32 calls the Rust friedel_multiplier function through C (float32).
func FriedelMultiplierF32(x float32, phases pure.Phases[float32], sigma, massFlux, diameter, fLiquidOnly, fGasOnly, g float32) (float32, error) {
	return result[float32]("x phases sigma mass_flux diameter f_liquid_only f_gas_only g", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_friedel_multiplier_f32(C.float(x), phases32(phases), C.float(sigma), C.float(massFlux), C.float(diameter), C.float(fLiquidOnly), C.float(fGasOnly), C.float(g), out, detail)
	})
}

// VoidWeightedDensityF32 calls the Rust void_weighted_density function through C (float32).
func VoidWeightedDensityF32(alpha float32, phases pure.Phases[float32]) (float32, error) {
	return result[float32]("alpha phases", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_void_weighted_density_f32(C.float(alpha), phases32(phases), out, detail)
	})
}

// MomentumDensityF32 calls the Rust momentum_density function through C (float32).
func MomentumDensityF32(x, alpha float32, phases pure.Phases[float32]) (float32, error) {
	return result[float32]("x alpha phases", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_momentum_density_f32(C.float(x), C.float(alpha), phases32(phases), out, detail)
	})
}

// HydrostaticGradientF32 calls the Rust hydrostatic_gradient function through C (float32).
func HydrostaticGradientF32(alpha float32, phases pure.Phases[float32], g, sinAngle float32) (float32, error) {
	return result[float32]("alpha phases g sin_angle", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_hydrostatic_gradient_f32(C.float(alpha), phases32(phases), C.float(g), C.float(sinAngle), out, detail)
	})
}

// GasVelocityF32 calls the Rust gas_velocity function through C (float32).
func GasVelocityF32(x, alpha float32, phases pure.Phases[float32], massFlux float32) (float32, error) {
	return result[float32]("x alpha phases mass_flux", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_gas_velocity_f32(C.float(x), C.float(alpha), phases32(phases), C.float(massFlux), out, detail)
	})
}

// LiquidVelocityF32 calls the Rust liquid_velocity function through C (float32).
func LiquidVelocityF32(x, alpha float32, phases pure.Phases[float32], massFlux float32) (float32, error) {
	return result[float32]("x alpha phases mass_flux", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_liquid_velocity_f32(C.float(x), C.float(alpha), phases32(phases), C.float(massFlux), out, detail)
	})
}

// DriftFluxVoidFractionF32 calls the Rust drift_flux_void_fraction function through C (float32).
func DriftFluxVoidFractionF32(x float32, phases pure.Phases[float32], massFlux, c0, driftVelocity float32) (float32, error) {
	return result[float32]("x phases mass_flux c0 drift_velocity", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_drift_flux_void_fraction_f32(C.float(x), phases32(phases), C.float(massFlux), C.float(c0), C.float(driftVelocity), out, detail)
	})
}

// RouhaniAxelssonVoidFractionF32 calls the Rust rouhani_axelsson_void_fraction function through C (float32).
func RouhaniAxelssonVoidFractionF32(x float32, phases pure.Phases[float32], sigma, massFlux, g float32) (float32, error) {
	return result[float32]("x phases sigma mass_flux g", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_rouhani_axelsson_void_fraction_f32(C.float(x), phases32(phases), C.float(sigma), C.float(massFlux), C.float(g), out, detail)
	})
}

// ChisholmBCoefficient calls the Rust chisholm_b_coefficient function through C (float64).
func ChisholmBCoefficient(gamma float64, massFlux float64) (float64, error) {
	return result[float64]("gamma mass_flux", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_chisholm_b_coefficient(C.double(gamma), C.double(massFlux), out, detail)
	})
}

// ChisholmBMultiplier calls the Rust chisholm_b_multiplier function through C (float64).
func ChisholmBMultiplier(x float64, dpLiquidOnly float64, dpGasOnly float64, massFlux float64) (float64, error) {
	return result[float64]("x dp_liquid_only dp_gas_only mass_flux", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_chisholm_b_multiplier(C.double(x), C.double(dpLiquidOnly), C.double(dpGasOnly), C.double(massFlux), out, detail)
	})
}

// ChisholmBGradient calls the Rust chisholm_b_gradient function through C (float64).
func ChisholmBGradient(x float64, dpLiquidOnly float64, dpGasOnly float64, massFlux float64) (float64, error) {
	return result[float64]("x dp_liquid_only dp_gas_only mass_flux", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_chisholm_b_gradient(C.double(x), C.double(dpLiquidOnly), C.double(dpGasOnly), C.double(massFlux), out, detail)
	})
}

// DriftFluxQuality calls the Rust drift_flux_quality function through C (float64).
func DriftFluxQuality(alpha float64, phases pure.Phases[float64], massFlux float64, c0 float64, driftVelocity float64) (float64, error) {
	return result[float64]("alpha phases mass_flux c0 drift_velocity", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_drift_flux_quality(C.double(alpha), phases64(phases), C.double(massFlux), C.double(c0), C.double(driftVelocity), out, detail)
	})
}

// TotalSuperficialVelocity calls the Rust total_superficial_velocity function through C (float64).
func TotalSuperficialVelocity(x float64, phases pure.Phases[float64], massFlux float64) (float64, error) {
	return result[float64]("x phases mass_flux", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_total_superficial_velocity(C.double(x), phases64(phases), C.double(massFlux), out, detail)
	})
}

// GronnerudMultiplier calls the Rust gronnerud_multiplier function through C (float64).
func GronnerudMultiplier(x float64, phases pure.Phases[float64], massFlux float64, diameter float64, g float64) (float64, error) {
	return result[float64]("x phases mass_flux diameter g", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_gronnerud_multiplier(C.double(x), phases64(phases), C.double(massFlux), C.double(diameter), C.double(g), out, detail)
	})
}

// GronnerudGradient calls the Rust gronnerud_gradient function through C (float64).
func GronnerudGradient(x float64, phases pure.Phases[float64], dpLiquidOnly float64, massFlux float64, diameter float64, g float64) (float64, error) {
	return result[float64]("x phases dp_liquid_only mass_flux diameter g", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_gronnerud_gradient(C.double(x), phases64(phases), C.double(dpLiquidOnly), C.double(massFlux), C.double(diameter), C.double(g), out, detail)
	})
}

// AccelerationPressureChange calls the Rust acceleration_pressure_change function through C (float64).
func AccelerationPressureChange(massFlux float64, xIn float64, alphaIn float64, phasesIn pure.Phases[float64], xOut float64, alphaOut float64, phasesOut pure.Phases[float64]) (float64, error) {
	return result[float64]("mass_flux x_in alpha_in phases_in x_out alpha_out phases_out", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_acceleration_pressure_change(C.double(massFlux), C.double(xIn), C.double(alphaIn), phases64(phasesIn), C.double(xOut), C.double(alphaOut), phases64(phasesOut), out, detail)
	})
}

// HomogeneousAccelerationPressureChange calls the Rust homogeneous_acceleration_pressure_change function through C (float64).
func HomogeneousAccelerationPressureChange(massFlux float64, xIn float64, phasesIn pure.Phases[float64], xOut float64, phasesOut pure.Phases[float64]) (float64, error) {
	return result[float64]("mass_flux x_in phases_in x_out phases_out", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_homogeneous_acceleration_pressure_change(C.double(massFlux), C.double(xIn), phases64(phasesIn), C.double(xOut), phases64(phasesOut), out, detail)
	})
}

// GregoryScottVoidFraction calls the Rust gregory_scott_void_fraction function through C (float64).
func GregoryScottVoidFraction(x float64, phases pure.Phases[float64]) (float64, error) {
	return result[float64]("x phases", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_gregory_scott_void_fraction(C.double(x), phases64(phases), out, detail)
	})
}

// NicklinWilkesDavidsonVoidFraction calls the Rust nicklin_wilkes_davidson_void_fraction function through C (float64).
func NicklinWilkesDavidsonVoidFraction(x float64, phases pure.Phases[float64], massFlux float64, diameter float64, g float64) (float64, error) {
	return result[float64]("x phases mass_flux diameter g", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction(C.double(x), phases64(phases), C.double(massFlux), C.double(diameter), C.double(g), out, detail)
	})
}

// DixVoidFraction calls the Rust dix_void_fraction function through C (float64).
func DixVoidFraction(x float64, phases pure.Phases[float64], sigma float64, massFlux float64, g float64) (float64, error) {
	return result[float64]("x phases sigma mass_flux g", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_dix_void_fraction(C.double(x), phases64(phases), C.double(sigma), C.double(massFlux), C.double(g), out, detail)
	})
}

// RouhaniAxelsson2VoidFraction calls the Rust rouhani_axelsson_2_void_fraction function through C (float64).
func RouhaniAxelsson2VoidFraction(x float64, phases pure.Phases[float64], sigma float64, massFlux float64, diameter float64, g float64) (float64, error) {
	return result[float64]("x phases sigma mass_flux diameter g", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_rouhani_axelsson_2_void_fraction(C.double(x), phases64(phases), C.double(sigma), C.double(massFlux), C.double(diameter), C.double(g), out, detail)
	})
}

// FauskeVoidFraction calls the Rust fauske_void_fraction function through C (float64).
func FauskeVoidFraction(x float64, phases pure.Phases[float64]) (float64, error) {
	return result[float64]("x phases", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_fauske_void_fraction(C.double(x), phases64(phases), out, detail)
	})
}

// HuqLothVoidFraction calls the Rust huq_loth_void_fraction function through C (float64).
func HuqLothVoidFraction(x float64, phases pure.Phases[float64]) (float64, error) {
	return result[float64]("x phases", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_huq_loth_void_fraction(C.double(x), phases64(phases), out, detail)
	})
}

// BaroczyVoidFraction calls the Rust baroczy_void_fraction function through C (float64).
func BaroczyVoidFraction(x float64, phases pure.Phases[float64]) (float64, error) {
	return result[float64]("x phases", func(out *C.double, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_baroczy_void_fraction(C.double(x), phases64(phases), out, detail)
	})
}

// ChisholmBCoefficientF32 calls the Rust chisholm_b_coefficient function through C (float32).
func ChisholmBCoefficientF32(gamma float32, massFlux float32) (float32, error) {
	return result[float32]("gamma mass_flux", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_chisholm_b_coefficient_f32(C.float(gamma), C.float(massFlux), out, detail)
	})
}

// ChisholmBMultiplierF32 calls the Rust chisholm_b_multiplier function through C (float32).
func ChisholmBMultiplierF32(x float32, dpLiquidOnly float32, dpGasOnly float32, massFlux float32) (float32, error) {
	return result[float32]("x dp_liquid_only dp_gas_only mass_flux", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_chisholm_b_multiplier_f32(C.float(x), C.float(dpLiquidOnly), C.float(dpGasOnly), C.float(massFlux), out, detail)
	})
}

// ChisholmBGradientF32 calls the Rust chisholm_b_gradient function through C (float32).
func ChisholmBGradientF32(x float32, dpLiquidOnly float32, dpGasOnly float32, massFlux float32) (float32, error) {
	return result[float32]("x dp_liquid_only dp_gas_only mass_flux", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_chisholm_b_gradient_f32(C.float(x), C.float(dpLiquidOnly), C.float(dpGasOnly), C.float(massFlux), out, detail)
	})
}

// DriftFluxQualityF32 calls the Rust drift_flux_quality function through C (float32).
func DriftFluxQualityF32(alpha float32, phases pure.Phases[float32], massFlux float32, c0 float32, driftVelocity float32) (float32, error) {
	return result[float32]("alpha phases mass_flux c0 drift_velocity", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_drift_flux_quality_f32(C.float(alpha), phases32(phases), C.float(massFlux), C.float(c0), C.float(driftVelocity), out, detail)
	})
}

// TotalSuperficialVelocityF32 calls the Rust total_superficial_velocity function through C (float32).
func TotalSuperficialVelocityF32(x float32, phases pure.Phases[float32], massFlux float32) (float32, error) {
	return result[float32]("x phases mass_flux", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_total_superficial_velocity_f32(C.float(x), phases32(phases), C.float(massFlux), out, detail)
	})
}

// GronnerudMultiplierF32 calls the Rust gronnerud_multiplier function through C (float32).
func GronnerudMultiplierF32(x float32, phases pure.Phases[float32], massFlux float32, diameter float32, g float32) (float32, error) {
	return result[float32]("x phases mass_flux diameter g", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_gronnerud_multiplier_f32(C.float(x), phases32(phases), C.float(massFlux), C.float(diameter), C.float(g), out, detail)
	})
}

// GronnerudGradientF32 calls the Rust gronnerud_gradient function through C (float32).
func GronnerudGradientF32(x float32, phases pure.Phases[float32], dpLiquidOnly float32, massFlux float32, diameter float32, g float32) (float32, error) {
	return result[float32]("x phases dp_liquid_only mass_flux diameter g", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_gronnerud_gradient_f32(C.float(x), phases32(phases), C.float(dpLiquidOnly), C.float(massFlux), C.float(diameter), C.float(g), out, detail)
	})
}

// AccelerationPressureChangeF32 calls the Rust acceleration_pressure_change function through C (float32).
func AccelerationPressureChangeF32(massFlux float32, xIn float32, alphaIn float32, phasesIn pure.Phases[float32], xOut float32, alphaOut float32, phasesOut pure.Phases[float32]) (float32, error) {
	return result[float32]("mass_flux x_in alpha_in phases_in x_out alpha_out phases_out", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_acceleration_pressure_change_f32(C.float(massFlux), C.float(xIn), C.float(alphaIn), phases32(phasesIn), C.float(xOut), C.float(alphaOut), phases32(phasesOut), out, detail)
	})
}

// HomogeneousAccelerationPressureChangeF32 calls the Rust homogeneous_acceleration_pressure_change function through C (float32).
func HomogeneousAccelerationPressureChangeF32(massFlux float32, xIn float32, phasesIn pure.Phases[float32], xOut float32, phasesOut pure.Phases[float32]) (float32, error) {
	return result[float32]("mass_flux x_in phases_in x_out phases_out", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_homogeneous_acceleration_pressure_change_f32(C.float(massFlux), C.float(xIn), phases32(phasesIn), C.float(xOut), phases32(phasesOut), out, detail)
	})
}

// GregoryScottVoidFractionF32 calls the Rust gregory_scott_void_fraction function through C (float32).
func GregoryScottVoidFractionF32(x float32, phases pure.Phases[float32]) (float32, error) {
	return result[float32]("x phases", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_gregory_scott_void_fraction_f32(C.float(x), phases32(phases), out, detail)
	})
}

// NicklinWilkesDavidsonVoidFractionF32 calls the Rust nicklin_wilkes_davidson_void_fraction function through C (float32).
func NicklinWilkesDavidsonVoidFractionF32(x float32, phases pure.Phases[float32], massFlux float32, diameter float32, g float32) (float32, error) {
	return result[float32]("x phases mass_flux diameter g", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction_f32(C.float(x), phases32(phases), C.float(massFlux), C.float(diameter), C.float(g), out, detail)
	})
}

// DixVoidFractionF32 calls the Rust dix_void_fraction function through C (float32).
func DixVoidFractionF32(x float32, phases pure.Phases[float32], sigma float32, massFlux float32, g float32) (float32, error) {
	return result[float32]("x phases sigma mass_flux g", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_dix_void_fraction_f32(C.float(x), phases32(phases), C.float(sigma), C.float(massFlux), C.float(g), out, detail)
	})
}

// RouhaniAxelsson2VoidFractionF32 calls the Rust rouhani_axelsson_2_void_fraction function through C (float32).
func RouhaniAxelsson2VoidFractionF32(x float32, phases pure.Phases[float32], sigma float32, massFlux float32, diameter float32, g float32) (float32, error) {
	return result[float32]("x phases sigma mass_flux diameter g", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_rouhani_axelsson_2_void_fraction_f32(C.float(x), phases32(phases), C.float(sigma), C.float(massFlux), C.float(diameter), C.float(g), out, detail)
	})
}

// FauskeVoidFractionF32 calls the Rust fauske_void_fraction function through C (float32).
func FauskeVoidFractionF32(x float32, phases pure.Phases[float32]) (float32, error) {
	return result[float32]("x phases", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_fauske_void_fraction_f32(C.float(x), phases32(phases), out, detail)
	})
}

// HuqLothVoidFractionF32 calls the Rust huq_loth_void_fraction function through C (float32).
func HuqLothVoidFractionF32(x float32, phases pure.Phases[float32]) (float32, error) {
	return result[float32]("x phases", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_huq_loth_void_fraction_f32(C.float(x), phases32(phases), out, detail)
	})
}

// BaroczyVoidFractionF32 calls the Rust baroczy_void_fraction function through C (float32).
func BaroczyVoidFractionF32(x float32, phases pure.Phases[float32]) (float32, error) {
	return result[float32]("x phases", func(out *C.float, detail *C.rm_fluidtwophase_error_detail) C.int32_t {
		return C.rm_fluidtwophase_baroczy_void_fraction_f32(C.float(x), phases32(phases), out, detail)
	})
}
