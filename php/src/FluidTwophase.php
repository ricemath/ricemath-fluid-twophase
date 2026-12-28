<?php
// DO NOT EDIT: made by tools/gen_php.py from the C headers.
declare(strict_types=1);

namespace RiceMath\FluidTwophase;

/** One static method for each function of the C library. */
final class FluidTwophase
{
    /** Call `rm_fluidtwophase_phases_new`. */
    public static function phasesNew(float $rhoLiquid, float $rhoGas, float $muLiquid, float $muGas): Phases
    {
        return Native::phasesOut('rm_fluidtwophase_phases_new', false, [$rhoLiquid, $rhoGas, $muLiquid, $muGas]);
    }

    /** Call `rm_fluidtwophase_phases_new_f32`. */
    public static function phasesNewF32(float $rhoLiquid, float $rhoGas, float $muLiquid, float $muGas): Phases
    {
        return Native::phasesOut('rm_fluidtwophase_phases_new_f32', true, [$rhoLiquid, $rhoGas, $muLiquid, $muGas]);
    }

    /** Call `rm_fluidtwophase_homogeneous_void_fraction`. */
    public static function homogeneousVoidFraction(float $x, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_homogeneous_void_fraction', false, [$x, $phases]);
    }

    /** Call `rm_fluidtwophase_homogeneous_void_fraction_f32`. */
    public static function homogeneousVoidFractionF32(float $x, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_homogeneous_void_fraction_f32', true, [$x, $phases]);
    }

    /** Call `rm_fluidtwophase_homogeneous_density`. */
    public static function homogeneousDensity(float $x, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_homogeneous_density', false, [$x, $phases]);
    }

    /** Call `rm_fluidtwophase_homogeneous_density_f32`. */
    public static function homogeneousDensityF32(float $x, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_homogeneous_density_f32', true, [$x, $phases]);
    }

    /** Call `rm_fluidtwophase_mcadams_viscosity`. */
    public static function mcadamsViscosity(float $x, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_mcadams_viscosity', false, [$x, $phases]);
    }

    /** Call `rm_fluidtwophase_mcadams_viscosity_f32`. */
    public static function mcadamsViscosityF32(float $x, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_mcadams_viscosity_f32', true, [$x, $phases]);
    }

    /** Call `rm_fluidtwophase_lockhart_martinelli_xtt`. */
    public static function lockhartMartinelliXtt(float $x, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_lockhart_martinelli_xtt', false, [$x, $phases]);
    }

    /** Call `rm_fluidtwophase_lockhart_martinelli_xtt_f32`. */
    public static function lockhartMartinelliXttF32(float $x, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_lockhart_martinelli_xtt_f32', true, [$x, $phases]);
    }

    /** Call `rm_fluidtwophase_slip_void_fraction`. */
    public static function slipVoidFraction(float $x, Phases $phases, float $slip): float
    {
        return Native::real('rm_fluidtwophase_slip_void_fraction', false, [$x, $phases, $slip]);
    }

    /** Call `rm_fluidtwophase_slip_void_fraction_f32`. */
    public static function slipVoidFractionF32(float $x, Phases $phases, float $slip): float
    {
        return Native::real('rm_fluidtwophase_slip_void_fraction_f32', true, [$x, $phases, $slip]);
    }

    /** Call `rm_fluidtwophase_zivi_void_fraction`. */
    public static function ziviVoidFraction(float $x, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_zivi_void_fraction', false, [$x, $phases]);
    }

    /** Call `rm_fluidtwophase_zivi_void_fraction_f32`. */
    public static function ziviVoidFractionF32(float $x, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_zivi_void_fraction_f32', true, [$x, $phases]);
    }

    /** Call `rm_fluidtwophase_chisholm_void_fraction`. */
    public static function chisholmVoidFraction(float $x, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_chisholm_void_fraction', false, [$x, $phases]);
    }

    /** Call `rm_fluidtwophase_chisholm_void_fraction_f32`. */
    public static function chisholmVoidFractionF32(float $x, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_chisholm_void_fraction_f32', true, [$x, $phases]);
    }

    /** Call `rm_fluidtwophase_smith_void_fraction`. */
    public static function smithVoidFraction(float $x, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_smith_void_fraction', false, [$x, $phases]);
    }

    /** Call `rm_fluidtwophase_smith_void_fraction_f32`. */
    public static function smithVoidFractionF32(float $x, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_smith_void_fraction_f32', true, [$x, $phases]);
    }

    /** Call `rm_fluidtwophase_armand_void_fraction`. */
    public static function armandVoidFraction(float $x, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_armand_void_fraction', false, [$x, $phases]);
    }

    /** Call `rm_fluidtwophase_armand_void_fraction_f32`. */
    public static function armandVoidFractionF32(float $x, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_armand_void_fraction_f32', true, [$x, $phases]);
    }

    /** Call `rm_fluidtwophase_lockhart_martinelli_void_fraction`. */
    public static function lockhartMartinelliVoidFraction(float $x, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_lockhart_martinelli_void_fraction', false, [$x, $phases]);
    }

    /** Call `rm_fluidtwophase_lockhart_martinelli_void_fraction_f32`. */
    public static function lockhartMartinelliVoidFractionF32(float $x, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_lockhart_martinelli_void_fraction_f32', true, [$x, $phases]);
    }

    /** Call `rm_fluidtwophase_martinelli_parameter`. */
    public static function martinelliParameter(float $dpLiquid, float $dpGas): float
    {
        return Native::real('rm_fluidtwophase_martinelli_parameter', false, [$dpLiquid, $dpGas]);
    }

    /** Call `rm_fluidtwophase_martinelli_parameter_f32`. */
    public static function martinelliParameterF32(float $dpLiquid, float $dpGas): float
    {
        return Native::real('rm_fluidtwophase_martinelli_parameter_f32', true, [$dpLiquid, $dpGas]);
    }

    /** Call `rm_fluidtwophase_chisholm_liquid_multiplier`. */
    public static function chisholmLiquidMultiplier(float $martinelli, float $c): float
    {
        return Native::real('rm_fluidtwophase_chisholm_liquid_multiplier', false, [$martinelli, $c]);
    }

    /** Call `rm_fluidtwophase_chisholm_liquid_multiplier_f32`. */
    public static function chisholmLiquidMultiplierF32(float $martinelli, float $c): float
    {
        return Native::real('rm_fluidtwophase_chisholm_liquid_multiplier_f32', true, [$martinelli, $c]);
    }

    /** Call `rm_fluidtwophase_chisholm_gas_multiplier`. */
    public static function chisholmGasMultiplier(float $martinelli, float $c): float
    {
        return Native::real('rm_fluidtwophase_chisholm_gas_multiplier', false, [$martinelli, $c]);
    }

    /** Call `rm_fluidtwophase_chisholm_gas_multiplier_f32`. */
    public static function chisholmGasMultiplierF32(float $martinelli, float $c): float
    {
        return Native::real('rm_fluidtwophase_chisholm_gas_multiplier_f32', true, [$martinelli, $c]);
    }

    /** Call `rm_fluidtwophase_lockhart_martinelli_gradient`. */
    public static function lockhartMartinelliGradient(float $dpLiquid, float $dpGas, float $c): float
    {
        return Native::real('rm_fluidtwophase_lockhart_martinelli_gradient', false, [$dpLiquid, $dpGas, $c]);
    }

    /** Call `rm_fluidtwophase_lockhart_martinelli_gradient_f32`. */
    public static function lockhartMartinelliGradientF32(float $dpLiquid, float $dpGas, float $c): float
    {
        return Native::real('rm_fluidtwophase_lockhart_martinelli_gradient_f32', true, [$dpLiquid, $dpGas, $c]);
    }

    /** Call `rm_fluidtwophase_equilibrium_quality`. */
    public static function equilibriumQuality(float $enthalpy, float $hLiquid, float $hGas): float
    {
        return Native::real('rm_fluidtwophase_equilibrium_quality', false, [$enthalpy, $hLiquid, $hGas]);
    }

    /** Call `rm_fluidtwophase_equilibrium_quality_f32`. */
    public static function equilibriumQualityF32(float $enthalpy, float $hLiquid, float $hGas): float
    {
        return Native::real('rm_fluidtwophase_equilibrium_quality_f32', true, [$enthalpy, $hLiquid, $hGas]);
    }

    /** Call `rm_fluidtwophase_two_phase_froude_number`. */
    public static function twoPhaseFroudeNumber(float $massFlux, float $density, float $diameter, float $g): float
    {
        return Native::real('rm_fluidtwophase_two_phase_froude_number', false, [$massFlux, $density, $diameter, $g]);
    }

    /** Call `rm_fluidtwophase_two_phase_froude_number_f32`. */
    public static function twoPhaseFroudeNumberF32(float $massFlux, float $density, float $diameter, float $g): float
    {
        return Native::real('rm_fluidtwophase_two_phase_froude_number_f32', true, [$massFlux, $density, $diameter, $g]);
    }

    /** Call `rm_fluidtwophase_two_phase_weber_number`. */
    public static function twoPhaseWeberNumber(float $massFlux, float $density, float $diameter, float $sigma): float
    {
        return Native::real('rm_fluidtwophase_two_phase_weber_number', false, [$massFlux, $density, $diameter, $sigma]);
    }

    /** Call `rm_fluidtwophase_two_phase_weber_number_f32`. */
    public static function twoPhaseWeberNumberF32(float $massFlux, float $density, float $diameter, float $sigma): float
    {
        return Native::real('rm_fluidtwophase_two_phase_weber_number_f32', true, [$massFlux, $density, $diameter, $sigma]);
    }

    /** Call `rm_fluidtwophase_friction_gradient`. */
    public static function frictionGradient(float $darcyF, float $massFlux, float $diameter, float $density): float
    {
        return Native::real('rm_fluidtwophase_friction_gradient', false, [$darcyF, $massFlux, $diameter, $density]);
    }

    /** Call `rm_fluidtwophase_friction_gradient_f32`. */
    public static function frictionGradientF32(float $darcyF, float $massFlux, float $diameter, float $density): float
    {
        return Native::real('rm_fluidtwophase_friction_gradient_f32', true, [$darcyF, $massFlux, $diameter, $density]);
    }

    /** Call `rm_fluidtwophase_muller_steinhagen_heck_gradient`. */
    public static function mullerSteinhagenHeckGradient(float $x, float $dpLiquidOnly, float $dpGasOnly): float
    {
        return Native::real('rm_fluidtwophase_muller_steinhagen_heck_gradient', false, [$x, $dpLiquidOnly, $dpGasOnly]);
    }

    /** Call `rm_fluidtwophase_muller_steinhagen_heck_gradient_f32`. */
    public static function mullerSteinhagenHeckGradientF32(float $x, float $dpLiquidOnly, float $dpGasOnly): float
    {
        return Native::real('rm_fluidtwophase_muller_steinhagen_heck_gradient_f32', true, [$x, $dpLiquidOnly, $dpGasOnly]);
    }

    /** Call `rm_fluidtwophase_superficial_gas_velocity`. */
    public static function superficialGasVelocity(float $x, Phases $phases, float $massFlux): float
    {
        return Native::real('rm_fluidtwophase_superficial_gas_velocity', false, [$x, $phases, $massFlux]);
    }

    /** Call `rm_fluidtwophase_superficial_gas_velocity_f32`. */
    public static function superficialGasVelocityF32(float $x, Phases $phases, float $massFlux): float
    {
        return Native::real('rm_fluidtwophase_superficial_gas_velocity_f32', true, [$x, $phases, $massFlux]);
    }

    /** Call `rm_fluidtwophase_superficial_liquid_velocity`. */
    public static function superficialLiquidVelocity(float $x, Phases $phases, float $massFlux): float
    {
        return Native::real('rm_fluidtwophase_superficial_liquid_velocity', false, [$x, $phases, $massFlux]);
    }

    /** Call `rm_fluidtwophase_superficial_liquid_velocity_f32`. */
    public static function superficialLiquidVelocityF32(float $x, Phases $phases, float $massFlux): float
    {
        return Native::real('rm_fluidtwophase_superficial_liquid_velocity_f32', true, [$x, $phases, $massFlux]);
    }

    /** Call `rm_fluidtwophase_slip_quality`. */
    public static function slipQuality(float $alpha, Phases $phases, float $slip): float
    {
        return Native::real('rm_fluidtwophase_slip_quality', false, [$alpha, $phases, $slip]);
    }

    /** Call `rm_fluidtwophase_slip_quality_f32`. */
    public static function slipQualityF32(float $alpha, Phases $phases, float $slip): float
    {
        return Native::real('rm_fluidtwophase_slip_quality_f32', true, [$alpha, $phases, $slip]);
    }

    /** Call `rm_fluidtwophase_slip_ratio`. */
    public static function slipRatio(float $x, float $alpha, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_slip_ratio', false, [$x, $alpha, $phases]);
    }

    /** Call `rm_fluidtwophase_slip_ratio_f32`. */
    public static function slipRatioF32(float $x, float $alpha, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_slip_ratio_f32', true, [$x, $alpha, $phases]);
    }

    /** Call `rm_fluidtwophase_friedel_multiplier`. */
    public static function friedelMultiplier(float $x, Phases $phases, float $sigma, float $massFlux, float $diameter, float $fLiquidOnly, float $fGasOnly, float $g): float
    {
        return Native::real('rm_fluidtwophase_friedel_multiplier', false, [$x, $phases, $sigma, $massFlux, $diameter, $fLiquidOnly, $fGasOnly, $g]);
    }

    /** Call `rm_fluidtwophase_friedel_multiplier_f32`. */
    public static function friedelMultiplierF32(float $x, Phases $phases, float $sigma, float $massFlux, float $diameter, float $fLiquidOnly, float $fGasOnly, float $g): float
    {
        return Native::real('rm_fluidtwophase_friedel_multiplier_f32', true, [$x, $phases, $sigma, $massFlux, $diameter, $fLiquidOnly, $fGasOnly, $g]);
    }

    /** Call `rm_fluidtwophase_void_weighted_density`. */
    public static function voidWeightedDensity(float $alpha, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_void_weighted_density', false, [$alpha, $phases]);
    }

    /** Call `rm_fluidtwophase_void_weighted_density_f32`. */
    public static function voidWeightedDensityF32(float $alpha, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_void_weighted_density_f32', true, [$alpha, $phases]);
    }

    /** Call `rm_fluidtwophase_momentum_density`. */
    public static function momentumDensity(float $x, float $alpha, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_momentum_density', false, [$x, $alpha, $phases]);
    }

    /** Call `rm_fluidtwophase_momentum_density_f32`. */
    public static function momentumDensityF32(float $x, float $alpha, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_momentum_density_f32', true, [$x, $alpha, $phases]);
    }

    /** Call `rm_fluidtwophase_hydrostatic_gradient`. */
    public static function hydrostaticGradient(float $alpha, Phases $phases, float $g, float $sinAngle): float
    {
        return Native::real('rm_fluidtwophase_hydrostatic_gradient', false, [$alpha, $phases, $g, $sinAngle]);
    }

    /** Call `rm_fluidtwophase_hydrostatic_gradient_f32`. */
    public static function hydrostaticGradientF32(float $alpha, Phases $phases, float $g, float $sinAngle): float
    {
        return Native::real('rm_fluidtwophase_hydrostatic_gradient_f32', true, [$alpha, $phases, $g, $sinAngle]);
    }

    /** Call `rm_fluidtwophase_gas_velocity`. */
    public static function gasVelocity(float $x, float $alpha, Phases $phases, float $massFlux): float
    {
        return Native::real('rm_fluidtwophase_gas_velocity', false, [$x, $alpha, $phases, $massFlux]);
    }

    /** Call `rm_fluidtwophase_gas_velocity_f32`. */
    public static function gasVelocityF32(float $x, float $alpha, Phases $phases, float $massFlux): float
    {
        return Native::real('rm_fluidtwophase_gas_velocity_f32', true, [$x, $alpha, $phases, $massFlux]);
    }

    /** Call `rm_fluidtwophase_liquid_velocity`. */
    public static function liquidVelocity(float $x, float $alpha, Phases $phases, float $massFlux): float
    {
        return Native::real('rm_fluidtwophase_liquid_velocity', false, [$x, $alpha, $phases, $massFlux]);
    }

    /** Call `rm_fluidtwophase_liquid_velocity_f32`. */
    public static function liquidVelocityF32(float $x, float $alpha, Phases $phases, float $massFlux): float
    {
        return Native::real('rm_fluidtwophase_liquid_velocity_f32', true, [$x, $alpha, $phases, $massFlux]);
    }

    /** Call `rm_fluidtwophase_drift_flux_void_fraction`. */
    public static function driftFluxVoidFraction(float $x, Phases $phases, float $massFlux, float $c0, float $driftVelocity): float
    {
        return Native::real('rm_fluidtwophase_drift_flux_void_fraction', false, [$x, $phases, $massFlux, $c0, $driftVelocity]);
    }

    /** Call `rm_fluidtwophase_drift_flux_void_fraction_f32`. */
    public static function driftFluxVoidFractionF32(float $x, Phases $phases, float $massFlux, float $c0, float $driftVelocity): float
    {
        return Native::real('rm_fluidtwophase_drift_flux_void_fraction_f32', true, [$x, $phases, $massFlux, $c0, $driftVelocity]);
    }

    /** Call `rm_fluidtwophase_rouhani_axelsson_void_fraction`. */
    public static function rouhaniAxelssonVoidFraction(float $x, Phases $phases, float $sigma, float $massFlux, float $g): float
    {
        return Native::real('rm_fluidtwophase_rouhani_axelsson_void_fraction', false, [$x, $phases, $sigma, $massFlux, $g]);
    }

    /** Call `rm_fluidtwophase_rouhani_axelsson_void_fraction_f32`. */
    public static function rouhaniAxelssonVoidFractionF32(float $x, Phases $phases, float $sigma, float $massFlux, float $g): float
    {
        return Native::real('rm_fluidtwophase_rouhani_axelsson_void_fraction_f32', true, [$x, $phases, $sigma, $massFlux, $g]);
    }

    /** Call `rm_fluidtwophase_chisholm_b_coefficient`. */
    public static function chisholmBCoefficient(float $gamma, float $massFlux): float
    {
        return Native::real('rm_fluidtwophase_chisholm_b_coefficient', false, [$gamma, $massFlux]);
    }

    /** Call `rm_fluidtwophase_chisholm_b_coefficient_f32`. */
    public static function chisholmBCoefficientF32(float $gamma, float $massFlux): float
    {
        return Native::real('rm_fluidtwophase_chisholm_b_coefficient_f32', true, [$gamma, $massFlux]);
    }

    /** Call `rm_fluidtwophase_chisholm_b_multiplier`. */
    public static function chisholmBMultiplier(float $x, float $dpLiquidOnly, float $dpGasOnly, float $massFlux): float
    {
        return Native::real('rm_fluidtwophase_chisholm_b_multiplier', false, [$x, $dpLiquidOnly, $dpGasOnly, $massFlux]);
    }

    /** Call `rm_fluidtwophase_chisholm_b_multiplier_f32`. */
    public static function chisholmBMultiplierF32(float $x, float $dpLiquidOnly, float $dpGasOnly, float $massFlux): float
    {
        return Native::real('rm_fluidtwophase_chisholm_b_multiplier_f32', true, [$x, $dpLiquidOnly, $dpGasOnly, $massFlux]);
    }

    /** Call `rm_fluidtwophase_chisholm_b_gradient`. */
    public static function chisholmBGradient(float $x, float $dpLiquidOnly, float $dpGasOnly, float $massFlux): float
    {
        return Native::real('rm_fluidtwophase_chisholm_b_gradient', false, [$x, $dpLiquidOnly, $dpGasOnly, $massFlux]);
    }

    /** Call `rm_fluidtwophase_chisholm_b_gradient_f32`. */
    public static function chisholmBGradientF32(float $x, float $dpLiquidOnly, float $dpGasOnly, float $massFlux): float
    {
        return Native::real('rm_fluidtwophase_chisholm_b_gradient_f32', true, [$x, $dpLiquidOnly, $dpGasOnly, $massFlux]);
    }

    /** Call `rm_fluidtwophase_drift_flux_quality`. */
    public static function driftFluxQuality(float $alpha, Phases $phases, float $massFlux, float $c0, float $driftVelocity): float
    {
        return Native::real('rm_fluidtwophase_drift_flux_quality', false, [$alpha, $phases, $massFlux, $c0, $driftVelocity]);
    }

    /** Call `rm_fluidtwophase_drift_flux_quality_f32`. */
    public static function driftFluxQualityF32(float $alpha, Phases $phases, float $massFlux, float $c0, float $driftVelocity): float
    {
        return Native::real('rm_fluidtwophase_drift_flux_quality_f32', true, [$alpha, $phases, $massFlux, $c0, $driftVelocity]);
    }

    /** Call `rm_fluidtwophase_total_superficial_velocity`. */
    public static function totalSuperficialVelocity(float $x, Phases $phases, float $massFlux): float
    {
        return Native::real('rm_fluidtwophase_total_superficial_velocity', false, [$x, $phases, $massFlux]);
    }

    /** Call `rm_fluidtwophase_total_superficial_velocity_f32`. */
    public static function totalSuperficialVelocityF32(float $x, Phases $phases, float $massFlux): float
    {
        return Native::real('rm_fluidtwophase_total_superficial_velocity_f32', true, [$x, $phases, $massFlux]);
    }

    /** Call `rm_fluidtwophase_thom_void_fraction`. */
    public static function thomVoidFraction(float $x, float $gamma): float
    {
        return Native::real('rm_fluidtwophase_thom_void_fraction', false, [$x, $gamma]);
    }

    /** Call `rm_fluidtwophase_thom_void_fraction_f32`. */
    public static function thomVoidFractionF32(float $x, float $gamma): float
    {
        return Native::real('rm_fluidtwophase_thom_void_fraction_f32', true, [$x, $gamma]);
    }

    /** Call `rm_fluidtwophase_thom_boiling_superheat`. */
    public static function thomBoilingSuperheat(float $heatFlux, float $pressure): float
    {
        return Native::real('rm_fluidtwophase_thom_boiling_superheat', false, [$heatFlux, $pressure]);
    }

    /** Call `rm_fluidtwophase_thom_boiling_superheat_f32`. */
    public static function thomBoilingSuperheatF32(float $heatFlux, float $pressure): float
    {
        return Native::real('rm_fluidtwophase_thom_boiling_superheat_f32', true, [$heatFlux, $pressure]);
    }

    /** Call `rm_fluidtwophase_cooper_pool_boiling_htc`. */
    public static function cooperPoolBoilingHtc(float $pR, float $roughnessUm, float $molarMass, float $heatFlux): float
    {
        return Native::real('rm_fluidtwophase_cooper_pool_boiling_htc', false, [$pR, $roughnessUm, $molarMass, $heatFlux]);
    }

    /** Call `rm_fluidtwophase_cooper_pool_boiling_htc_f32`. */
    public static function cooperPoolBoilingHtcF32(float $pR, float $roughnessUm, float $molarMass, float $heatFlux): float
    {
        return Native::real('rm_fluidtwophase_cooper_pool_boiling_htc_f32', true, [$pR, $roughnessUm, $molarMass, $heatFlux]);
    }

    /** Call `rm_fluidtwophase_chen_enhancement_factor`. */
    public static function chenEnhancementFactor(float $xTt): float
    {
        return Native::real('rm_fluidtwophase_chen_enhancement_factor', false, [$xTt]);
    }

    /** Call `rm_fluidtwophase_chen_enhancement_factor_f32`. */
    public static function chenEnhancementFactorF32(float $xTt): float
    {
        return Native::real('rm_fluidtwophase_chen_enhancement_factor_f32', true, [$xTt]);
    }

    /** Call `rm_fluidtwophase_chen_suppression_factor`. */
    public static function chenSuppressionFactor(float $reTp): float
    {
        return Native::real('rm_fluidtwophase_chen_suppression_factor', false, [$reTp]);
    }

    /** Call `rm_fluidtwophase_chen_suppression_factor_f32`. */
    public static function chenSuppressionFactorF32(float $reTp): float
    {
        return Native::real('rm_fluidtwophase_chen_suppression_factor_f32', true, [$reTp]);
    }

    /** Call `rm_fluidtwophase_nusselt_vertical_condensation_htc`. */
    public static function nusseltVerticalCondensationHtc(float $rhoLiquid, float $rhoGas, float $muLiquid, float $kLiquid, float $hFg, float $g, float $length, float $deltaT): float
    {
        return Native::real('rm_fluidtwophase_nusselt_vertical_condensation_htc', false, [$rhoLiquid, $rhoGas, $muLiquid, $kLiquid, $hFg, $g, $length, $deltaT]);
    }

    /** Call `rm_fluidtwophase_nusselt_vertical_condensation_htc_f32`. */
    public static function nusseltVerticalCondensationHtcF32(float $rhoLiquid, float $rhoGas, float $muLiquid, float $kLiquid, float $hFg, float $g, float $length, float $deltaT): float
    {
        return Native::real('rm_fluidtwophase_nusselt_vertical_condensation_htc_f32', true, [$rhoLiquid, $rhoGas, $muLiquid, $kLiquid, $hFg, $g, $length, $deltaT]);
    }

    /** Call `rm_fluidtwophase_shah_condensation_htc`. */
    public static function shahCondensationHtc(float $hLiquid, float $x, float $pR): float
    {
        return Native::real('rm_fluidtwophase_shah_condensation_htc', false, [$hLiquid, $x, $pR]);
    }

    /** Call `rm_fluidtwophase_shah_condensation_htc_f32`. */
    public static function shahCondensationHtcF32(float $hLiquid, float $x, float $pR): float
    {
        return Native::real('rm_fluidtwophase_shah_condensation_htc_f32', true, [$hLiquid, $x, $pR]);
    }

    /** Call `rm_fluidtwophase_critical_pressure_ratio_leung`. */
    public static function criticalPressureRatioLeung(float $w): float
    {
        return Native::real('rm_fluidtwophase_critical_pressure_ratio_leung', false, [$w]);
    }

    /** Call `rm_fluidtwophase_critical_pressure_ratio_leung_f32`. */
    public static function criticalPressureRatioLeungF32(float $w): float
    {
        return Native::real('rm_fluidtwophase_critical_pressure_ratio_leung_f32', true, [$w]);
    }

    /** Call `rm_fluidtwophase_critical_mass_flux_leung`. */
    public static function criticalMassFluxLeung(float $w, float $p0, float $rho0): float
    {
        return Native::real('rm_fluidtwophase_critical_mass_flux_leung', false, [$w, $p0, $rho0]);
    }

    /** Call `rm_fluidtwophase_critical_mass_flux_leung_f32`. */
    public static function criticalMassFluxLeungF32(float $w, float $p0, float $rho0): float
    {
        return Native::real('rm_fluidtwophase_critical_mass_flux_leung_f32', true, [$w, $p0, $rho0]);
    }

    /** Call `rm_fluidtwophase_critical_slip_ratio_fauske`. */
    public static function criticalSlipRatioFauske(float $rhoLiquid, float $rhoGas): float
    {
        return Native::real('rm_fluidtwophase_critical_slip_ratio_fauske', false, [$rhoLiquid, $rhoGas]);
    }

    /** Call `rm_fluidtwophase_critical_slip_ratio_fauske_f32`. */
    public static function criticalSlipRatioFauskeF32(float $rhoLiquid, float $rhoGas): float
    {
        return Native::real('rm_fluidtwophase_critical_slip_ratio_fauske_f32', true, [$rhoLiquid, $rhoGas]);
    }

    /** Call `rm_fluidtwophase_critical_slip_ratio_moody`. */
    public static function criticalSlipRatioMoody(float $rhoLiquid, float $rhoGas): float
    {
        return Native::real('rm_fluidtwophase_critical_slip_ratio_moody', false, [$rhoLiquid, $rhoGas]);
    }

    /** Call `rm_fluidtwophase_critical_slip_ratio_moody_f32`. */
    public static function criticalSlipRatioMoodyF32(float $rhoLiquid, float $rhoGas): float
    {
        return Native::real('rm_fluidtwophase_critical_slip_ratio_moody_f32', true, [$rhoLiquid, $rhoGas]);
    }

    /** Call `rm_fluidtwophase_fitting_multiplier_homogeneous`. */
    public static function fittingMultiplierHomogeneous(float $x, float $rhoLiquid, float $rhoGas): float
    {
        return Native::real('rm_fluidtwophase_fitting_multiplier_homogeneous', false, [$x, $rhoLiquid, $rhoGas]);
    }

    /** Call `rm_fluidtwophase_fitting_multiplier_homogeneous_f32`. */
    public static function fittingMultiplierHomogeneousF32(float $x, float $rhoLiquid, float $rhoGas): float
    {
        return Native::real('rm_fluidtwophase_fitting_multiplier_homogeneous_f32', true, [$x, $rhoLiquid, $rhoGas]);
    }

    /** Call `rm_fluidtwophase_fitting_multiplier_chisholm`. */
    public static function fittingMultiplierChisholm(float $x, float $rhoLiquid, float $rhoGas, float $b): float
    {
        return Native::real('rm_fluidtwophase_fitting_multiplier_chisholm', false, [$x, $rhoLiquid, $rhoGas, $b]);
    }

    /** Call `rm_fluidtwophase_fitting_multiplier_chisholm_f32`. */
    public static function fittingMultiplierChisholmF32(float $x, float $rhoLiquid, float $rhoGas, float $b): float
    {
        return Native::real('rm_fluidtwophase_fitting_multiplier_chisholm_f32', true, [$x, $rhoLiquid, $rhoGas, $b]);
    }

    /** Call `rm_fluidtwophase_gronnerud_multiplier`. */
    public static function gronnerudMultiplier(float $x, Phases $phases, float $massFlux, float $diameter, float $g): float
    {
        return Native::real('rm_fluidtwophase_gronnerud_multiplier', false, [$x, $phases, $massFlux, $diameter, $g]);
    }

    /** Call `rm_fluidtwophase_gronnerud_multiplier_f32`. */
    public static function gronnerudMultiplierF32(float $x, Phases $phases, float $massFlux, float $diameter, float $g): float
    {
        return Native::real('rm_fluidtwophase_gronnerud_multiplier_f32', true, [$x, $phases, $massFlux, $diameter, $g]);
    }

    /** Call `rm_fluidtwophase_gronnerud_gradient`. */
    public static function gronnerudGradient(float $x, Phases $phases, float $dpLiquidOnly, float $massFlux, float $diameter, float $g): float
    {
        return Native::real('rm_fluidtwophase_gronnerud_gradient', false, [$x, $phases, $dpLiquidOnly, $massFlux, $diameter, $g]);
    }

    /** Call `rm_fluidtwophase_gronnerud_gradient_f32`. */
    public static function gronnerudGradientF32(float $x, Phases $phases, float $dpLiquidOnly, float $massFlux, float $diameter, float $g): float
    {
        return Native::real('rm_fluidtwophase_gronnerud_gradient_f32', true, [$x, $phases, $dpLiquidOnly, $massFlux, $diameter, $g]);
    }

    /** Call `rm_fluidtwophase_acceleration_pressure_change`. */
    public static function accelerationPressureChange(float $massFlux, float $xIn, float $alphaIn, Phases $phasesIn, float $xOut, float $alphaOut, Phases $phasesOut): float
    {
        return Native::real('rm_fluidtwophase_acceleration_pressure_change', false, [$massFlux, $xIn, $alphaIn, $phasesIn, $xOut, $alphaOut, $phasesOut]);
    }

    /** Call `rm_fluidtwophase_acceleration_pressure_change_f32`. */
    public static function accelerationPressureChangeF32(float $massFlux, float $xIn, float $alphaIn, Phases $phasesIn, float $xOut, float $alphaOut, Phases $phasesOut): float
    {
        return Native::real('rm_fluidtwophase_acceleration_pressure_change_f32', true, [$massFlux, $xIn, $alphaIn, $phasesIn, $xOut, $alphaOut, $phasesOut]);
    }

    /** Call `rm_fluidtwophase_homogeneous_acceleration_pressure_change`. */
    public static function homogeneousAccelerationPressureChange(float $massFlux, float $xIn, Phases $phasesIn, float $xOut, Phases $phasesOut): float
    {
        return Native::real('rm_fluidtwophase_homogeneous_acceleration_pressure_change', false, [$massFlux, $xIn, $phasesIn, $xOut, $phasesOut]);
    }

    /** Call `rm_fluidtwophase_homogeneous_acceleration_pressure_change_f32`. */
    public static function homogeneousAccelerationPressureChangeF32(float $massFlux, float $xIn, Phases $phasesIn, float $xOut, Phases $phasesOut): float
    {
        return Native::real('rm_fluidtwophase_homogeneous_acceleration_pressure_change_f32', true, [$massFlux, $xIn, $phasesIn, $xOut, $phasesOut]);
    }

    /** Call `rm_fluidtwophase_gregory_scott_void_fraction`. */
    public static function gregoryScottVoidFraction(float $x, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_gregory_scott_void_fraction', false, [$x, $phases]);
    }

    /** Call `rm_fluidtwophase_gregory_scott_void_fraction_f32`. */
    public static function gregoryScottVoidFractionF32(float $x, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_gregory_scott_void_fraction_f32', true, [$x, $phases]);
    }

    /** Call `rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction`. */
    public static function nicklinWilkesDavidsonVoidFraction(float $x, Phases $phases, float $massFlux, float $diameter, float $g): float
    {
        return Native::real('rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction', false, [$x, $phases, $massFlux, $diameter, $g]);
    }

    /** Call `rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction_f32`. */
    public static function nicklinWilkesDavidsonVoidFractionF32(float $x, Phases $phases, float $massFlux, float $diameter, float $g): float
    {
        return Native::real('rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction_f32', true, [$x, $phases, $massFlux, $diameter, $g]);
    }

    /** Call `rm_fluidtwophase_dix_void_fraction`. */
    public static function dixVoidFraction(float $x, Phases $phases, float $sigma, float $massFlux, float $g): float
    {
        return Native::real('rm_fluidtwophase_dix_void_fraction', false, [$x, $phases, $sigma, $massFlux, $g]);
    }

    /** Call `rm_fluidtwophase_dix_void_fraction_f32`. */
    public static function dixVoidFractionF32(float $x, Phases $phases, float $sigma, float $massFlux, float $g): float
    {
        return Native::real('rm_fluidtwophase_dix_void_fraction_f32', true, [$x, $phases, $sigma, $massFlux, $g]);
    }

    /** Call `rm_fluidtwophase_rouhani_axelsson_2_void_fraction`. */
    public static function rouhaniAxelsson2VoidFraction(float $x, Phases $phases, float $sigma, float $massFlux, float $diameter, float $g): float
    {
        return Native::real('rm_fluidtwophase_rouhani_axelsson_2_void_fraction', false, [$x, $phases, $sigma, $massFlux, $diameter, $g]);
    }

    /** Call `rm_fluidtwophase_rouhani_axelsson_2_void_fraction_f32`. */
    public static function rouhaniAxelsson2VoidFractionF32(float $x, Phases $phases, float $sigma, float $massFlux, float $diameter, float $g): float
    {
        return Native::real('rm_fluidtwophase_rouhani_axelsson_2_void_fraction_f32', true, [$x, $phases, $sigma, $massFlux, $diameter, $g]);
    }

    /** Call `rm_fluidtwophase_fauske_void_fraction`. */
    public static function fauskeVoidFraction(float $x, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_fauske_void_fraction', false, [$x, $phases]);
    }

    /** Call `rm_fluidtwophase_fauske_void_fraction_f32`. */
    public static function fauskeVoidFractionF32(float $x, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_fauske_void_fraction_f32', true, [$x, $phases]);
    }

    /** Call `rm_fluidtwophase_huq_loth_void_fraction`. */
    public static function huqLothVoidFraction(float $x, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_huq_loth_void_fraction', false, [$x, $phases]);
    }

    /** Call `rm_fluidtwophase_huq_loth_void_fraction_f32`. */
    public static function huqLothVoidFractionF32(float $x, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_huq_loth_void_fraction_f32', true, [$x, $phases]);
    }

    /** Call `rm_fluidtwophase_baroczy_void_fraction`. */
    public static function baroczyVoidFraction(float $x, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_baroczy_void_fraction', false, [$x, $phases]);
    }

    /** Call `rm_fluidtwophase_baroczy_void_fraction_f32`. */
    public static function baroczyVoidFractionF32(float $x, Phases $phases): float
    {
        return Native::real('rm_fluidtwophase_baroczy_void_fraction_f32', true, [$x, $phases]);
    }

    /** Call `rm_fluidtwophase_homogeneous_void_fraction_propagate` with 5 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function homogeneousVoidFractionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_homogeneous_void_fraction_propagate', false, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_homogeneous_void_fraction_propagate_f32` with 5 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function homogeneousVoidFractionPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_homogeneous_void_fraction_propagate_f32', true, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_homogeneous_density_propagate` with 5 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function homogeneousDensityPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_homogeneous_density_propagate', false, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_homogeneous_density_propagate_f32` with 5 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function homogeneousDensityPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_homogeneous_density_propagate_f32', true, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_mcadams_viscosity_propagate` with 5 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function mcadamsViscosityPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_mcadams_viscosity_propagate', false, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_mcadams_viscosity_propagate_f32` with 5 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function mcadamsViscosityPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_mcadams_viscosity_propagate_f32', true, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_lockhart_martinelli_xtt_propagate` with 5 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function lockhartMartinelliXttPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_lockhart_martinelli_xtt_propagate', false, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_lockhart_martinelli_xtt_propagate_f32` with 5 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function lockhartMartinelliXttPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_lockhart_martinelli_xtt_propagate_f32', true, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_slip_void_fraction_propagate` with 6 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas, slip. */
    public static function slipVoidFractionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_slip_void_fraction_propagate', false, 6, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_slip_void_fraction_propagate_f32` with 6 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas, slip. */
    public static function slipVoidFractionPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_slip_void_fraction_propagate_f32', true, 6, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_zivi_void_fraction_propagate` with 5 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function ziviVoidFractionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_zivi_void_fraction_propagate', false, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_zivi_void_fraction_propagate_f32` with 5 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function ziviVoidFractionPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_zivi_void_fraction_propagate_f32', true, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_chisholm_void_fraction_propagate` with 5 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function chisholmVoidFractionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_chisholm_void_fraction_propagate', false, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_chisholm_void_fraction_propagate_f32` with 5 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function chisholmVoidFractionPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_chisholm_void_fraction_propagate_f32', true, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_smith_void_fraction_propagate` with 5 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function smithVoidFractionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_smith_void_fraction_propagate', false, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_smith_void_fraction_propagate_f32` with 5 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function smithVoidFractionPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_smith_void_fraction_propagate_f32', true, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_armand_void_fraction_propagate` with 5 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function armandVoidFractionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_armand_void_fraction_propagate', false, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_armand_void_fraction_propagate_f32` with 5 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function armandVoidFractionPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_armand_void_fraction_propagate_f32', true, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_lockhart_martinelli_void_fraction_propagate` with 5 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function lockhartMartinelliVoidFractionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_lockhart_martinelli_void_fraction_propagate', false, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_lockhart_martinelli_void_fraction_propagate_f32` with 5 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function lockhartMartinelliVoidFractionPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_lockhart_martinelli_void_fraction_propagate_f32', true, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_martinelli_parameter_propagate` with 2 inputs in this order: dp_liquid, dp_gas. */
    public static function martinelliParameterPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_martinelli_parameter_propagate', false, 2, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_martinelli_parameter_propagate_f32` with 2 inputs in this order: dp_liquid, dp_gas. */
    public static function martinelliParameterPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_martinelli_parameter_propagate_f32', true, 2, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_chisholm_liquid_multiplier_propagate` with 2 inputs in this order: martinelli, c. */
    public static function chisholmLiquidMultiplierPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_chisholm_liquid_multiplier_propagate', false, 2, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_chisholm_liquid_multiplier_propagate_f32` with 2 inputs in this order: martinelli, c. */
    public static function chisholmLiquidMultiplierPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_chisholm_liquid_multiplier_propagate_f32', true, 2, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_chisholm_gas_multiplier_propagate` with 2 inputs in this order: martinelli, c. */
    public static function chisholmGasMultiplierPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_chisholm_gas_multiplier_propagate', false, 2, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_chisholm_gas_multiplier_propagate_f32` with 2 inputs in this order: martinelli, c. */
    public static function chisholmGasMultiplierPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_chisholm_gas_multiplier_propagate_f32', true, 2, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_lockhart_martinelli_gradient_propagate` with 3 inputs in this order: dp_liquid, dp_gas, c. */
    public static function lockhartMartinelliGradientPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_lockhart_martinelli_gradient_propagate', false, 3, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_lockhart_martinelli_gradient_propagate_f32` with 3 inputs in this order: dp_liquid, dp_gas, c. */
    public static function lockhartMartinelliGradientPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_lockhart_martinelli_gradient_propagate_f32', true, 3, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_equilibrium_quality_propagate` with 3 inputs in this order: enthalpy, h_liquid, h_gas. */
    public static function equilibriumQualityPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_equilibrium_quality_propagate', false, 3, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_equilibrium_quality_propagate_f32` with 3 inputs in this order: enthalpy, h_liquid, h_gas. */
    public static function equilibriumQualityPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_equilibrium_quality_propagate_f32', true, 3, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_two_phase_froude_number_propagate` with 4 inputs in this order: mass_flux, density, diameter, g. */
    public static function twoPhaseFroudeNumberPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_two_phase_froude_number_propagate', false, 4, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_two_phase_froude_number_propagate_f32` with 4 inputs in this order: mass_flux, density, diameter, g. */
    public static function twoPhaseFroudeNumberPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_two_phase_froude_number_propagate_f32', true, 4, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_two_phase_weber_number_propagate` with 4 inputs in this order: mass_flux, density, diameter, sigma. */
    public static function twoPhaseWeberNumberPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_two_phase_weber_number_propagate', false, 4, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_two_phase_weber_number_propagate_f32` with 4 inputs in this order: mass_flux, density, diameter, sigma. */
    public static function twoPhaseWeberNumberPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_two_phase_weber_number_propagate_f32', true, 4, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_friction_gradient_propagate` with 4 inputs in this order: darcy_f, mass_flux, diameter, density. */
    public static function frictionGradientPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_friction_gradient_propagate', false, 4, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_friction_gradient_propagate_f32` with 4 inputs in this order: darcy_f, mass_flux, diameter, density. */
    public static function frictionGradientPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_friction_gradient_propagate_f32', true, 4, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_muller_steinhagen_heck_gradient_propagate` with 3 inputs in this order: x, dp_liquid_only, dp_gas_only. */
    public static function mullerSteinhagenHeckGradientPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_muller_steinhagen_heck_gradient_propagate', false, 3, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_muller_steinhagen_heck_gradient_propagate_f32` with 3 inputs in this order: x, dp_liquid_only, dp_gas_only. */
    public static function mullerSteinhagenHeckGradientPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_muller_steinhagen_heck_gradient_propagate_f32', true, 3, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_superficial_gas_velocity_propagate` with 6 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas, mass_flux. */
    public static function superficialGasVelocityPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_superficial_gas_velocity_propagate', false, 6, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_superficial_gas_velocity_propagate_f32` with 6 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas, mass_flux. */
    public static function superficialGasVelocityPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_superficial_gas_velocity_propagate_f32', true, 6, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_superficial_liquid_velocity_propagate` with 6 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas, mass_flux. */
    public static function superficialLiquidVelocityPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_superficial_liquid_velocity_propagate', false, 6, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_superficial_liquid_velocity_propagate_f32` with 6 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas, mass_flux. */
    public static function superficialLiquidVelocityPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_superficial_liquid_velocity_propagate_f32', true, 6, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_slip_quality_propagate` with 6 inputs in this order: alpha, rho_liquid, rho_gas, mu_liquid, mu_gas, slip. */
    public static function slipQualityPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_slip_quality_propagate', false, 6, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_slip_quality_propagate_f32` with 6 inputs in this order: alpha, rho_liquid, rho_gas, mu_liquid, mu_gas, slip. */
    public static function slipQualityPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_slip_quality_propagate_f32', true, 6, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_slip_ratio_propagate` with 6 inputs in this order: x, alpha, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function slipRatioPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_slip_ratio_propagate', false, 6, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_slip_ratio_propagate_f32` with 6 inputs in this order: x, alpha, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function slipRatioPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_slip_ratio_propagate_f32', true, 6, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_friedel_multiplier_propagate` with 11 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas, sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g. */
    public static function friedelMultiplierPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_friedel_multiplier_propagate', false, 11, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_friedel_multiplier_propagate_f32` with 11 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas, sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g. */
    public static function friedelMultiplierPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_friedel_multiplier_propagate_f32', true, 11, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_void_weighted_density_propagate` with 5 inputs in this order: alpha, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function voidWeightedDensityPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_void_weighted_density_propagate', false, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_void_weighted_density_propagate_f32` with 5 inputs in this order: alpha, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function voidWeightedDensityPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_void_weighted_density_propagate_f32', true, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_momentum_density_propagate` with 6 inputs in this order: x, alpha, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function momentumDensityPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_momentum_density_propagate', false, 6, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_momentum_density_propagate_f32` with 6 inputs in this order: x, alpha, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function momentumDensityPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_momentum_density_propagate_f32', true, 6, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_hydrostatic_gradient_propagate` with 7 inputs in this order: alpha, rho_liquid, rho_gas, mu_liquid, mu_gas, g, sin_angle. */
    public static function hydrostaticGradientPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_hydrostatic_gradient_propagate', false, 7, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_hydrostatic_gradient_propagate_f32` with 7 inputs in this order: alpha, rho_liquid, rho_gas, mu_liquid, mu_gas, g, sin_angle. */
    public static function hydrostaticGradientPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_hydrostatic_gradient_propagate_f32', true, 7, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_gas_velocity_propagate` with 7 inputs in this order: x, alpha, rho_liquid, rho_gas, mu_liquid, mu_gas, mass_flux. */
    public static function gasVelocityPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_gas_velocity_propagate', false, 7, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_gas_velocity_propagate_f32` with 7 inputs in this order: x, alpha, rho_liquid, rho_gas, mu_liquid, mu_gas, mass_flux. */
    public static function gasVelocityPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_gas_velocity_propagate_f32', true, 7, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_liquid_velocity_propagate` with 7 inputs in this order: x, alpha, rho_liquid, rho_gas, mu_liquid, mu_gas, mass_flux. */
    public static function liquidVelocityPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_liquid_velocity_propagate', false, 7, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_liquid_velocity_propagate_f32` with 7 inputs in this order: x, alpha, rho_liquid, rho_gas, mu_liquid, mu_gas, mass_flux. */
    public static function liquidVelocityPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_liquid_velocity_propagate_f32', true, 7, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_drift_flux_void_fraction_propagate` with 8 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas, mass_flux, c0, drift_velocity. */
    public static function driftFluxVoidFractionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_drift_flux_void_fraction_propagate', false, 8, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_drift_flux_void_fraction_propagate_f32` with 8 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas, mass_flux, c0, drift_velocity. */
    public static function driftFluxVoidFractionPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_drift_flux_void_fraction_propagate_f32', true, 8, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_rouhani_axelsson_void_fraction_propagate` with 8 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas, sigma, mass_flux, g. */
    public static function rouhaniAxelssonVoidFractionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_rouhani_axelsson_void_fraction_propagate', false, 8, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_rouhani_axelsson_void_fraction_propagate_f32` with 8 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas, sigma, mass_flux, g. */
    public static function rouhaniAxelssonVoidFractionPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_rouhani_axelsson_void_fraction_propagate_f32', true, 8, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_chisholm_b_coefficient_propagate` with 2 inputs in this order: gamma, mass_flux. */
    public static function chisholmBCoefficientPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_chisholm_b_coefficient_propagate', false, 2, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_chisholm_b_coefficient_propagate_f32` with 2 inputs in this order: gamma, mass_flux. */
    public static function chisholmBCoefficientPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_chisholm_b_coefficient_propagate_f32', true, 2, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_chisholm_b_multiplier_propagate` with 4 inputs in this order: x, dp_liquid_only, dp_gas_only, mass_flux. */
    public static function chisholmBMultiplierPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_chisholm_b_multiplier_propagate', false, 4, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_chisholm_b_multiplier_propagate_f32` with 4 inputs in this order: x, dp_liquid_only, dp_gas_only, mass_flux. */
    public static function chisholmBMultiplierPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_chisholm_b_multiplier_propagate_f32', true, 4, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_chisholm_b_gradient_propagate` with 4 inputs in this order: x, dp_liquid_only, dp_gas_only, mass_flux. */
    public static function chisholmBGradientPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_chisholm_b_gradient_propagate', false, 4, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_chisholm_b_gradient_propagate_f32` with 4 inputs in this order: x, dp_liquid_only, dp_gas_only, mass_flux. */
    public static function chisholmBGradientPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_chisholm_b_gradient_propagate_f32', true, 4, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_drift_flux_quality_propagate` with 8 inputs in this order: alpha, rho_liquid, rho_gas, mu_liquid, mu_gas, mass_flux, c0, drift_velocity. */
    public static function driftFluxQualityPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_drift_flux_quality_propagate', false, 8, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_drift_flux_quality_propagate_f32` with 8 inputs in this order: alpha, rho_liquid, rho_gas, mu_liquid, mu_gas, mass_flux, c0, drift_velocity. */
    public static function driftFluxQualityPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_drift_flux_quality_propagate_f32', true, 8, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_total_superficial_velocity_propagate` with 6 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas, mass_flux. */
    public static function totalSuperficialVelocityPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_total_superficial_velocity_propagate', false, 6, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_total_superficial_velocity_propagate_f32` with 6 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas, mass_flux. */
    public static function totalSuperficialVelocityPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_total_superficial_velocity_propagate_f32', true, 6, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_thom_void_fraction_propagate` with 2 inputs in this order: x, gamma. */
    public static function thomVoidFractionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_thom_void_fraction_propagate', false, 2, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_thom_void_fraction_propagate_f32` with 2 inputs in this order: x, gamma. */
    public static function thomVoidFractionPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_thom_void_fraction_propagate_f32', true, 2, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_thom_boiling_superheat_propagate` with 2 inputs in this order: heat_flux, pressure. */
    public static function thomBoilingSuperheatPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_thom_boiling_superheat_propagate', false, 2, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_thom_boiling_superheat_propagate_f32` with 2 inputs in this order: heat_flux, pressure. */
    public static function thomBoilingSuperheatPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_thom_boiling_superheat_propagate_f32', true, 2, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_cooper_pool_boiling_htc_propagate` with 4 inputs in this order: p_r, roughness_um, molar_mass, heat_flux. */
    public static function cooperPoolBoilingHtcPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_cooper_pool_boiling_htc_propagate', false, 4, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_cooper_pool_boiling_htc_propagate_f32` with 4 inputs in this order: p_r, roughness_um, molar_mass, heat_flux. */
    public static function cooperPoolBoilingHtcPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_cooper_pool_boiling_htc_propagate_f32', true, 4, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_chen_enhancement_factor_propagate` with 1 inputs in this order: x_tt. */
    public static function chenEnhancementFactorPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_chen_enhancement_factor_propagate', false, 1, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_chen_enhancement_factor_propagate_f32` with 1 inputs in this order: x_tt. */
    public static function chenEnhancementFactorPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_chen_enhancement_factor_propagate_f32', true, 1, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_chen_suppression_factor_propagate` with 1 inputs in this order: re_tp. */
    public static function chenSuppressionFactorPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_chen_suppression_factor_propagate', false, 1, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_chen_suppression_factor_propagate_f32` with 1 inputs in this order: re_tp. */
    public static function chenSuppressionFactorPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_chen_suppression_factor_propagate_f32', true, 1, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_nusselt_vertical_condensation_htc_propagate` with 8 inputs in this order: rho_liquid, rho_gas, mu_liquid, k_liquid, h_fg, g, length, delta_t. */
    public static function nusseltVerticalCondensationHtcPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_nusselt_vertical_condensation_htc_propagate', false, 8, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_nusselt_vertical_condensation_htc_propagate_f32` with 8 inputs in this order: rho_liquid, rho_gas, mu_liquid, k_liquid, h_fg, g, length, delta_t. */
    public static function nusseltVerticalCondensationHtcPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_nusselt_vertical_condensation_htc_propagate_f32', true, 8, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_shah_condensation_htc_propagate` with 3 inputs in this order: h_liquid, x, p_r. */
    public static function shahCondensationHtcPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_shah_condensation_htc_propagate', false, 3, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_shah_condensation_htc_propagate_f32` with 3 inputs in this order: h_liquid, x, p_r. */
    public static function shahCondensationHtcPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_shah_condensation_htc_propagate_f32', true, 3, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_critical_pressure_ratio_leung_propagate` with 1 inputs in this order: w. */
    public static function criticalPressureRatioLeungPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_critical_pressure_ratio_leung_propagate', false, 1, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_critical_pressure_ratio_leung_propagate_f32` with 1 inputs in this order: w. */
    public static function criticalPressureRatioLeungPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_critical_pressure_ratio_leung_propagate_f32', true, 1, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_critical_mass_flux_leung_propagate` with 3 inputs in this order: w, p0, rho0. */
    public static function criticalMassFluxLeungPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_critical_mass_flux_leung_propagate', false, 3, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_critical_mass_flux_leung_propagate_f32` with 3 inputs in this order: w, p0, rho0. */
    public static function criticalMassFluxLeungPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_critical_mass_flux_leung_propagate_f32', true, 3, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_critical_slip_ratio_fauske_propagate` with 2 inputs in this order: rho_liquid, rho_gas. */
    public static function criticalSlipRatioFauskePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_critical_slip_ratio_fauske_propagate', false, 2, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_critical_slip_ratio_fauske_propagate_f32` with 2 inputs in this order: rho_liquid, rho_gas. */
    public static function criticalSlipRatioFauskePropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_critical_slip_ratio_fauske_propagate_f32', true, 2, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_critical_slip_ratio_moody_propagate` with 2 inputs in this order: rho_liquid, rho_gas. */
    public static function criticalSlipRatioMoodyPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_critical_slip_ratio_moody_propagate', false, 2, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_critical_slip_ratio_moody_propagate_f32` with 2 inputs in this order: rho_liquid, rho_gas. */
    public static function criticalSlipRatioMoodyPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_critical_slip_ratio_moody_propagate_f32', true, 2, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_fitting_multiplier_homogeneous_propagate` with 3 inputs in this order: x, rho_liquid, rho_gas. */
    public static function fittingMultiplierHomogeneousPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_fitting_multiplier_homogeneous_propagate', false, 3, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_fitting_multiplier_homogeneous_propagate_f32` with 3 inputs in this order: x, rho_liquid, rho_gas. */
    public static function fittingMultiplierHomogeneousPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_fitting_multiplier_homogeneous_propagate_f32', true, 3, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_fitting_multiplier_chisholm_propagate` with 4 inputs in this order: x, rho_liquid, rho_gas, b. */
    public static function fittingMultiplierChisholmPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_fitting_multiplier_chisholm_propagate', false, 4, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_fitting_multiplier_chisholm_propagate_f32` with 4 inputs in this order: x, rho_liquid, rho_gas, b. */
    public static function fittingMultiplierChisholmPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_fitting_multiplier_chisholm_propagate_f32', true, 4, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_gronnerud_multiplier_propagate` with 8 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas, mass_flux, diameter, g. */
    public static function gronnerudMultiplierPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_gronnerud_multiplier_propagate', false, 8, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_gronnerud_multiplier_propagate_f32` with 8 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas, mass_flux, diameter, g. */
    public static function gronnerudMultiplierPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_gronnerud_multiplier_propagate_f32', true, 8, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_gronnerud_gradient_propagate` with 9 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas, dp_liquid_only, mass_flux, diameter, g. */
    public static function gronnerudGradientPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_gronnerud_gradient_propagate', false, 9, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_gronnerud_gradient_propagate_f32` with 9 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas, dp_liquid_only, mass_flux, diameter, g. */
    public static function gronnerudGradientPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_gronnerud_gradient_propagate_f32', true, 9, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_acceleration_pressure_change_propagate` with 13 inputs in this order: mass_flux, x_in, alpha_in, rho_liquid_in, rho_gas_in, mu_liquid_in, mu_gas_in, x_out, alpha_out, rho_liquid_out, rho_gas_out, mu_liquid_out, mu_gas_out. */
    public static function accelerationPressureChangePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_acceleration_pressure_change_propagate', false, 13, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_acceleration_pressure_change_propagate_f32` with 13 inputs in this order: mass_flux, x_in, alpha_in, rho_liquid_in, rho_gas_in, mu_liquid_in, mu_gas_in, x_out, alpha_out, rho_liquid_out, rho_gas_out, mu_liquid_out, mu_gas_out. */
    public static function accelerationPressureChangePropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_acceleration_pressure_change_propagate_f32', true, 13, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_homogeneous_acceleration_pressure_change_propagate` with 11 inputs in this order: mass_flux, x_in, rho_liquid_in, rho_gas_in, mu_liquid_in, mu_gas_in, x_out, rho_liquid_out, rho_gas_out, mu_liquid_out, mu_gas_out. */
    public static function homogeneousAccelerationPressureChangePropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_homogeneous_acceleration_pressure_change_propagate', false, 11, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_homogeneous_acceleration_pressure_change_propagate_f32` with 11 inputs in this order: mass_flux, x_in, rho_liquid_in, rho_gas_in, mu_liquid_in, mu_gas_in, x_out, rho_liquid_out, rho_gas_out, mu_liquid_out, mu_gas_out. */
    public static function homogeneousAccelerationPressureChangePropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_homogeneous_acceleration_pressure_change_propagate_f32', true, 11, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_gregory_scott_void_fraction_propagate` with 5 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function gregoryScottVoidFractionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_gregory_scott_void_fraction_propagate', false, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_gregory_scott_void_fraction_propagate_f32` with 5 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function gregoryScottVoidFractionPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_gregory_scott_void_fraction_propagate_f32', true, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction_propagate` with 8 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas, mass_flux, diameter, g. */
    public static function nicklinWilkesDavidsonVoidFractionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction_propagate', false, 8, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction_propagate_f32` with 8 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas, mass_flux, diameter, g. */
    public static function nicklinWilkesDavidsonVoidFractionPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction_propagate_f32', true, 8, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_dix_void_fraction_propagate` with 8 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas, sigma, mass_flux, g. */
    public static function dixVoidFractionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_dix_void_fraction_propagate', false, 8, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_dix_void_fraction_propagate_f32` with 8 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas, sigma, mass_flux, g. */
    public static function dixVoidFractionPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_dix_void_fraction_propagate_f32', true, 8, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_rouhani_axelsson_2_void_fraction_propagate` with 9 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas, sigma, mass_flux, diameter, g. */
    public static function rouhaniAxelsson2VoidFractionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_rouhani_axelsson_2_void_fraction_propagate', false, 9, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_rouhani_axelsson_2_void_fraction_propagate_f32` with 9 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas, sigma, mass_flux, diameter, g. */
    public static function rouhaniAxelsson2VoidFractionPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_rouhani_axelsson_2_void_fraction_propagate_f32', true, 9, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_fauske_void_fraction_propagate` with 5 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function fauskeVoidFractionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_fauske_void_fraction_propagate', false, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_fauske_void_fraction_propagate_f32` with 5 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function fauskeVoidFractionPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_fauske_void_fraction_propagate_f32', true, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_huq_loth_void_fraction_propagate` with 5 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function huqLothVoidFractionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_huq_loth_void_fraction_propagate', false, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_huq_loth_void_fraction_propagate_f32` with 5 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function huqLothVoidFractionPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_huq_loth_void_fraction_propagate_f32', true, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_baroczy_void_fraction_propagate` with 5 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function baroczyVoidFractionPropagate(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_baroczy_void_fraction_propagate', false, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluidtwophase_baroczy_void_fraction_propagate_f32` with 5 inputs in this order: x, rho_liquid, rho_gas, mu_liquid, mu_gas. */
    public static function baroczyVoidFractionPropagateF32(array $values, array $stdDevs, ?array $corr = null, bool $gradient = false): MeasuredResult
    {
        return Native::propagate('rm_fluidtwophase_baroczy_void_fraction_propagate_f32', true, 5, $values, $stdDevs, $corr, $gradient);
    }

    /** Call `rm_fluid_twophase_homogeneous_void_fraction_u`. */
    public static function homogeneousVoidFractionMeasured(Measured $x, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_homogeneous_void_fraction_u', false, [$x, $phases]);
    }

    /** Call `rm_fluid_twophase_homogeneous_void_fraction_f32_u`. */
    public static function homogeneousVoidFractionMeasuredF32(Measured $x, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_homogeneous_void_fraction_f32_u', true, [$x, $phases]);
    }

    /** Call `rm_fluid_twophase_homogeneous_density_u`. */
    public static function homogeneousDensityMeasured(Measured $x, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_homogeneous_density_u', false, [$x, $phases]);
    }

    /** Call `rm_fluid_twophase_homogeneous_density_f32_u`. */
    public static function homogeneousDensityMeasuredF32(Measured $x, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_homogeneous_density_f32_u', true, [$x, $phases]);
    }

    /** Call `rm_fluid_twophase_mcadams_viscosity_u`. */
    public static function mcadamsViscosityMeasured(Measured $x, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_mcadams_viscosity_u', false, [$x, $phases]);
    }

    /** Call `rm_fluid_twophase_mcadams_viscosity_f32_u`. */
    public static function mcadamsViscosityMeasuredF32(Measured $x, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_mcadams_viscosity_f32_u', true, [$x, $phases]);
    }

    /** Call `rm_fluid_twophase_lockhart_martinelli_xtt_u`. */
    public static function lockhartMartinelliXttMeasured(Measured $x, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_lockhart_martinelli_xtt_u', false, [$x, $phases]);
    }

    /** Call `rm_fluid_twophase_lockhart_martinelli_xtt_f32_u`. */
    public static function lockhartMartinelliXttMeasuredF32(Measured $x, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_lockhart_martinelli_xtt_f32_u', true, [$x, $phases]);
    }

    /** Call `rm_fluid_twophase_slip_void_fraction_u`. */
    public static function slipVoidFractionMeasured(Measured $x, MeasuredPhases $phases, Measured $slip): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_slip_void_fraction_u', false, [$x, $phases, $slip]);
    }

    /** Call `rm_fluid_twophase_slip_void_fraction_f32_u`. */
    public static function slipVoidFractionMeasuredF32(Measured $x, MeasuredPhases $phases, Measured $slip): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_slip_void_fraction_f32_u', true, [$x, $phases, $slip]);
    }

    /** Call `rm_fluid_twophase_zivi_void_fraction_u`. */
    public static function ziviVoidFractionMeasured(Measured $x, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_zivi_void_fraction_u', false, [$x, $phases]);
    }

    /** Call `rm_fluid_twophase_zivi_void_fraction_f32_u`. */
    public static function ziviVoidFractionMeasuredF32(Measured $x, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_zivi_void_fraction_f32_u', true, [$x, $phases]);
    }

    /** Call `rm_fluid_twophase_chisholm_void_fraction_u`. */
    public static function chisholmVoidFractionMeasured(Measured $x, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_chisholm_void_fraction_u', false, [$x, $phases]);
    }

    /** Call `rm_fluid_twophase_chisholm_void_fraction_f32_u`. */
    public static function chisholmVoidFractionMeasuredF32(Measured $x, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_chisholm_void_fraction_f32_u', true, [$x, $phases]);
    }

    /** Call `rm_fluid_twophase_smith_void_fraction_u`. */
    public static function smithVoidFractionMeasured(Measured $x, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_smith_void_fraction_u', false, [$x, $phases]);
    }

    /** Call `rm_fluid_twophase_smith_void_fraction_f32_u`. */
    public static function smithVoidFractionMeasuredF32(Measured $x, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_smith_void_fraction_f32_u', true, [$x, $phases]);
    }

    /** Call `rm_fluid_twophase_armand_void_fraction_u`. */
    public static function armandVoidFractionMeasured(Measured $x, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_armand_void_fraction_u', false, [$x, $phases]);
    }

    /** Call `rm_fluid_twophase_armand_void_fraction_f32_u`. */
    public static function armandVoidFractionMeasuredF32(Measured $x, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_armand_void_fraction_f32_u', true, [$x, $phases]);
    }

    /** Call `rm_fluid_twophase_lockhart_martinelli_void_fraction_u`. */
    public static function lockhartMartinelliVoidFractionMeasured(Measured $x, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_lockhart_martinelli_void_fraction_u', false, [$x, $phases]);
    }

    /** Call `rm_fluid_twophase_lockhart_martinelli_void_fraction_f32_u`. */
    public static function lockhartMartinelliVoidFractionMeasuredF32(Measured $x, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_lockhart_martinelli_void_fraction_f32_u', true, [$x, $phases]);
    }

    /** Call `rm_fluid_twophase_martinelli_parameter_u`. */
    public static function martinelliParameterMeasured(Measured $dpLiquid, Measured $dpGas): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_martinelli_parameter_u', false, [$dpLiquid, $dpGas]);
    }

    /** Call `rm_fluid_twophase_martinelli_parameter_f32_u`. */
    public static function martinelliParameterMeasuredF32(Measured $dpLiquid, Measured $dpGas): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_martinelli_parameter_f32_u', true, [$dpLiquid, $dpGas]);
    }

    /** Call `rm_fluid_twophase_chisholm_liquid_multiplier_u`. */
    public static function chisholmLiquidMultiplierMeasured(Measured $martinelli, Measured $c): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_chisholm_liquid_multiplier_u', false, [$martinelli, $c]);
    }

    /** Call `rm_fluid_twophase_chisholm_liquid_multiplier_f32_u`. */
    public static function chisholmLiquidMultiplierMeasuredF32(Measured $martinelli, Measured $c): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_chisholm_liquid_multiplier_f32_u', true, [$martinelli, $c]);
    }

    /** Call `rm_fluid_twophase_chisholm_gas_multiplier_u`. */
    public static function chisholmGasMultiplierMeasured(Measured $martinelli, Measured $c): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_chisholm_gas_multiplier_u', false, [$martinelli, $c]);
    }

    /** Call `rm_fluid_twophase_chisholm_gas_multiplier_f32_u`. */
    public static function chisholmGasMultiplierMeasuredF32(Measured $martinelli, Measured $c): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_chisholm_gas_multiplier_f32_u', true, [$martinelli, $c]);
    }

    /** Call `rm_fluid_twophase_lockhart_martinelli_gradient_u`. */
    public static function lockhartMartinelliGradientMeasured(Measured $dpLiquid, Measured $dpGas, Measured $c): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_lockhart_martinelli_gradient_u', false, [$dpLiquid, $dpGas, $c]);
    }

    /** Call `rm_fluid_twophase_lockhart_martinelli_gradient_f32_u`. */
    public static function lockhartMartinelliGradientMeasuredF32(Measured $dpLiquid, Measured $dpGas, Measured $c): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_lockhart_martinelli_gradient_f32_u', true, [$dpLiquid, $dpGas, $c]);
    }

    /** Call `rm_fluid_twophase_equilibrium_quality_u`. */
    public static function equilibriumQualityMeasured(Measured $enthalpy, Measured $hLiquid, Measured $hGas): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_equilibrium_quality_u', false, [$enthalpy, $hLiquid, $hGas]);
    }

    /** Call `rm_fluid_twophase_equilibrium_quality_f32_u`. */
    public static function equilibriumQualityMeasuredF32(Measured $enthalpy, Measured $hLiquid, Measured $hGas): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_equilibrium_quality_f32_u', true, [$enthalpy, $hLiquid, $hGas]);
    }

    /** Call `rm_fluid_twophase_two_phase_froude_number_u`. */
    public static function twoPhaseFroudeNumberMeasured(Measured $massFlux, Measured $density, Measured $diameter, Measured $g): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_two_phase_froude_number_u', false, [$massFlux, $density, $diameter, $g]);
    }

    /** Call `rm_fluid_twophase_two_phase_froude_number_f32_u`. */
    public static function twoPhaseFroudeNumberMeasuredF32(Measured $massFlux, Measured $density, Measured $diameter, Measured $g): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_two_phase_froude_number_f32_u', true, [$massFlux, $density, $diameter, $g]);
    }

    /** Call `rm_fluid_twophase_two_phase_weber_number_u`. */
    public static function twoPhaseWeberNumberMeasured(Measured $massFlux, Measured $density, Measured $diameter, Measured $sigma): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_two_phase_weber_number_u', false, [$massFlux, $density, $diameter, $sigma]);
    }

    /** Call `rm_fluid_twophase_two_phase_weber_number_f32_u`. */
    public static function twoPhaseWeberNumberMeasuredF32(Measured $massFlux, Measured $density, Measured $diameter, Measured $sigma): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_two_phase_weber_number_f32_u', true, [$massFlux, $density, $diameter, $sigma]);
    }

    /** Call `rm_fluid_twophase_friction_gradient_u`. */
    public static function frictionGradientMeasured(Measured $darcyF, Measured $massFlux, Measured $diameter, Measured $density): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_friction_gradient_u', false, [$darcyF, $massFlux, $diameter, $density]);
    }

    /** Call `rm_fluid_twophase_friction_gradient_f32_u`. */
    public static function frictionGradientMeasuredF32(Measured $darcyF, Measured $massFlux, Measured $diameter, Measured $density): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_friction_gradient_f32_u', true, [$darcyF, $massFlux, $diameter, $density]);
    }

    /** Call `rm_fluid_twophase_muller_steinhagen_heck_gradient_u`. */
    public static function mullerSteinhagenHeckGradientMeasured(Measured $x, Measured $dpLiquidOnly, Measured $dpGasOnly): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_muller_steinhagen_heck_gradient_u', false, [$x, $dpLiquidOnly, $dpGasOnly]);
    }

    /** Call `rm_fluid_twophase_muller_steinhagen_heck_gradient_f32_u`. */
    public static function mullerSteinhagenHeckGradientMeasuredF32(Measured $x, Measured $dpLiquidOnly, Measured $dpGasOnly): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_muller_steinhagen_heck_gradient_f32_u', true, [$x, $dpLiquidOnly, $dpGasOnly]);
    }

    /** Call `rm_fluid_twophase_superficial_gas_velocity_u`. */
    public static function superficialGasVelocityMeasured(Measured $x, MeasuredPhases $phases, Measured $massFlux): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_superficial_gas_velocity_u', false, [$x, $phases, $massFlux]);
    }

    /** Call `rm_fluid_twophase_superficial_gas_velocity_f32_u`. */
    public static function superficialGasVelocityMeasuredF32(Measured $x, MeasuredPhases $phases, Measured $massFlux): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_superficial_gas_velocity_f32_u', true, [$x, $phases, $massFlux]);
    }

    /** Call `rm_fluid_twophase_superficial_liquid_velocity_u`. */
    public static function superficialLiquidVelocityMeasured(Measured $x, MeasuredPhases $phases, Measured $massFlux): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_superficial_liquid_velocity_u', false, [$x, $phases, $massFlux]);
    }

    /** Call `rm_fluid_twophase_superficial_liquid_velocity_f32_u`. */
    public static function superficialLiquidVelocityMeasuredF32(Measured $x, MeasuredPhases $phases, Measured $massFlux): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_superficial_liquid_velocity_f32_u', true, [$x, $phases, $massFlux]);
    }

    /** Call `rm_fluid_twophase_slip_quality_u`. */
    public static function slipQualityMeasured(Measured $alpha, MeasuredPhases $phases, Measured $slip): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_slip_quality_u', false, [$alpha, $phases, $slip]);
    }

    /** Call `rm_fluid_twophase_slip_quality_f32_u`. */
    public static function slipQualityMeasuredF32(Measured $alpha, MeasuredPhases $phases, Measured $slip): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_slip_quality_f32_u', true, [$alpha, $phases, $slip]);
    }

    /** Call `rm_fluid_twophase_slip_ratio_u`. */
    public static function slipRatioMeasured(Measured $x, Measured $alpha, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_slip_ratio_u', false, [$x, $alpha, $phases]);
    }

    /** Call `rm_fluid_twophase_slip_ratio_f32_u`. */
    public static function slipRatioMeasuredF32(Measured $x, Measured $alpha, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_slip_ratio_f32_u', true, [$x, $alpha, $phases]);
    }

    /** Call `rm_fluid_twophase_friedel_multiplier_u`. */
    public static function friedelMultiplierMeasured(Measured $x, MeasuredPhases $phases, Measured $sigma, Measured $massFlux, Measured $diameter, Measured $fLiquidOnly, Measured $fGasOnly, Measured $g): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_friedel_multiplier_u', false, [$x, $phases, $sigma, $massFlux, $diameter, $fLiquidOnly, $fGasOnly, $g]);
    }

    /** Call `rm_fluid_twophase_friedel_multiplier_f32_u`. */
    public static function friedelMultiplierMeasuredF32(Measured $x, MeasuredPhases $phases, Measured $sigma, Measured $massFlux, Measured $diameter, Measured $fLiquidOnly, Measured $fGasOnly, Measured $g): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_friedel_multiplier_f32_u', true, [$x, $phases, $sigma, $massFlux, $diameter, $fLiquidOnly, $fGasOnly, $g]);
    }

    /** Call `rm_fluid_twophase_void_weighted_density_u`. */
    public static function voidWeightedDensityMeasured(Measured $alpha, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_void_weighted_density_u', false, [$alpha, $phases]);
    }

    /** Call `rm_fluid_twophase_void_weighted_density_f32_u`. */
    public static function voidWeightedDensityMeasuredF32(Measured $alpha, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_void_weighted_density_f32_u', true, [$alpha, $phases]);
    }

    /** Call `rm_fluid_twophase_momentum_density_u`. */
    public static function momentumDensityMeasured(Measured $x, Measured $alpha, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_momentum_density_u', false, [$x, $alpha, $phases]);
    }

    /** Call `rm_fluid_twophase_momentum_density_f32_u`. */
    public static function momentumDensityMeasuredF32(Measured $x, Measured $alpha, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_momentum_density_f32_u', true, [$x, $alpha, $phases]);
    }

    /** Call `rm_fluid_twophase_hydrostatic_gradient_u`. */
    public static function hydrostaticGradientMeasured(Measured $alpha, MeasuredPhases $phases, Measured $g, Measured $sinAngle): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_hydrostatic_gradient_u', false, [$alpha, $phases, $g, $sinAngle]);
    }

    /** Call `rm_fluid_twophase_hydrostatic_gradient_f32_u`. */
    public static function hydrostaticGradientMeasuredF32(Measured $alpha, MeasuredPhases $phases, Measured $g, Measured $sinAngle): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_hydrostatic_gradient_f32_u', true, [$alpha, $phases, $g, $sinAngle]);
    }

    /** Call `rm_fluid_twophase_gas_velocity_u`. */
    public static function gasVelocityMeasured(Measured $x, Measured $alpha, MeasuredPhases $phases, Measured $massFlux): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_gas_velocity_u', false, [$x, $alpha, $phases, $massFlux]);
    }

    /** Call `rm_fluid_twophase_gas_velocity_f32_u`. */
    public static function gasVelocityMeasuredF32(Measured $x, Measured $alpha, MeasuredPhases $phases, Measured $massFlux): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_gas_velocity_f32_u', true, [$x, $alpha, $phases, $massFlux]);
    }

    /** Call `rm_fluid_twophase_liquid_velocity_u`. */
    public static function liquidVelocityMeasured(Measured $x, Measured $alpha, MeasuredPhases $phases, Measured $massFlux): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_liquid_velocity_u', false, [$x, $alpha, $phases, $massFlux]);
    }

    /** Call `rm_fluid_twophase_liquid_velocity_f32_u`. */
    public static function liquidVelocityMeasuredF32(Measured $x, Measured $alpha, MeasuredPhases $phases, Measured $massFlux): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_liquid_velocity_f32_u', true, [$x, $alpha, $phases, $massFlux]);
    }

    /** Call `rm_fluid_twophase_drift_flux_void_fraction_u`. */
    public static function driftFluxVoidFractionMeasured(Measured $x, MeasuredPhases $phases, Measured $massFlux, Measured $c0, Measured $driftVelocity): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_drift_flux_void_fraction_u', false, [$x, $phases, $massFlux, $c0, $driftVelocity]);
    }

    /** Call `rm_fluid_twophase_drift_flux_void_fraction_f32_u`. */
    public static function driftFluxVoidFractionMeasuredF32(Measured $x, MeasuredPhases $phases, Measured $massFlux, Measured $c0, Measured $driftVelocity): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_drift_flux_void_fraction_f32_u', true, [$x, $phases, $massFlux, $c0, $driftVelocity]);
    }

    /** Call `rm_fluid_twophase_rouhani_axelsson_void_fraction_u`. */
    public static function rouhaniAxelssonVoidFractionMeasured(Measured $x, MeasuredPhases $phases, Measured $sigma, Measured $massFlux, Measured $g): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_rouhani_axelsson_void_fraction_u', false, [$x, $phases, $sigma, $massFlux, $g]);
    }

    /** Call `rm_fluid_twophase_rouhani_axelsson_void_fraction_f32_u`. */
    public static function rouhaniAxelssonVoidFractionMeasuredF32(Measured $x, MeasuredPhases $phases, Measured $sigma, Measured $massFlux, Measured $g): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_rouhani_axelsson_void_fraction_f32_u', true, [$x, $phases, $sigma, $massFlux, $g]);
    }

    /** Call `rm_fluid_twophase_chisholm_b_coefficient_u`. */
    public static function chisholmBCoefficientMeasured(Measured $gamma, Measured $massFlux): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_chisholm_b_coefficient_u', false, [$gamma, $massFlux]);
    }

    /** Call `rm_fluid_twophase_chisholm_b_coefficient_f32_u`. */
    public static function chisholmBCoefficientMeasuredF32(Measured $gamma, Measured $massFlux): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_chisholm_b_coefficient_f32_u', true, [$gamma, $massFlux]);
    }

    /** Call `rm_fluid_twophase_chisholm_b_multiplier_u`. */
    public static function chisholmBMultiplierMeasured(Measured $x, Measured $dpLiquidOnly, Measured $dpGasOnly, Measured $massFlux): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_chisholm_b_multiplier_u', false, [$x, $dpLiquidOnly, $dpGasOnly, $massFlux]);
    }

    /** Call `rm_fluid_twophase_chisholm_b_multiplier_f32_u`. */
    public static function chisholmBMultiplierMeasuredF32(Measured $x, Measured $dpLiquidOnly, Measured $dpGasOnly, Measured $massFlux): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_chisholm_b_multiplier_f32_u', true, [$x, $dpLiquidOnly, $dpGasOnly, $massFlux]);
    }

    /** Call `rm_fluid_twophase_chisholm_b_gradient_u`. */
    public static function chisholmBGradientMeasured(Measured $x, Measured $dpLiquidOnly, Measured $dpGasOnly, Measured $massFlux): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_chisholm_b_gradient_u', false, [$x, $dpLiquidOnly, $dpGasOnly, $massFlux]);
    }

    /** Call `rm_fluid_twophase_chisholm_b_gradient_f32_u`. */
    public static function chisholmBGradientMeasuredF32(Measured $x, Measured $dpLiquidOnly, Measured $dpGasOnly, Measured $massFlux): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_chisholm_b_gradient_f32_u', true, [$x, $dpLiquidOnly, $dpGasOnly, $massFlux]);
    }

    /** Call `rm_fluid_twophase_drift_flux_quality_u`. */
    public static function driftFluxQualityMeasured(Measured $alpha, MeasuredPhases $phases, Measured $massFlux, Measured $c0, Measured $driftVelocity): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_drift_flux_quality_u', false, [$alpha, $phases, $massFlux, $c0, $driftVelocity]);
    }

    /** Call `rm_fluid_twophase_drift_flux_quality_f32_u`. */
    public static function driftFluxQualityMeasuredF32(Measured $alpha, MeasuredPhases $phases, Measured $massFlux, Measured $c0, Measured $driftVelocity): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_drift_flux_quality_f32_u', true, [$alpha, $phases, $massFlux, $c0, $driftVelocity]);
    }

    /** Call `rm_fluid_twophase_total_superficial_velocity_u`. */
    public static function totalSuperficialVelocityMeasured(Measured $x, MeasuredPhases $phases, Measured $massFlux): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_total_superficial_velocity_u', false, [$x, $phases, $massFlux]);
    }

    /** Call `rm_fluid_twophase_total_superficial_velocity_f32_u`. */
    public static function totalSuperficialVelocityMeasuredF32(Measured $x, MeasuredPhases $phases, Measured $massFlux): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_total_superficial_velocity_f32_u', true, [$x, $phases, $massFlux]);
    }

    /** Call `rm_fluid_twophase_thom_void_fraction_u`. */
    public static function thomVoidFractionMeasured(Measured $x, Measured $gamma): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_thom_void_fraction_u', false, [$x, $gamma]);
    }

    /** Call `rm_fluid_twophase_thom_void_fraction_f32_u`. */
    public static function thomVoidFractionMeasuredF32(Measured $x, Measured $gamma): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_thom_void_fraction_f32_u', true, [$x, $gamma]);
    }

    /** Call `rm_fluid_twophase_thom_boiling_superheat_u`. */
    public static function thomBoilingSuperheatMeasured(Measured $heatFlux, Measured $pressure): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_thom_boiling_superheat_u', false, [$heatFlux, $pressure]);
    }

    /** Call `rm_fluid_twophase_thom_boiling_superheat_f32_u`. */
    public static function thomBoilingSuperheatMeasuredF32(Measured $heatFlux, Measured $pressure): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_thom_boiling_superheat_f32_u', true, [$heatFlux, $pressure]);
    }

    /** Call `rm_fluid_twophase_cooper_pool_boiling_htc_u`. */
    public static function cooperPoolBoilingHtcMeasured(Measured $pR, Measured $roughnessUm, Measured $molarMass, Measured $heatFlux): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_cooper_pool_boiling_htc_u', false, [$pR, $roughnessUm, $molarMass, $heatFlux]);
    }

    /** Call `rm_fluid_twophase_cooper_pool_boiling_htc_f32_u`. */
    public static function cooperPoolBoilingHtcMeasuredF32(Measured $pR, Measured $roughnessUm, Measured $molarMass, Measured $heatFlux): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_cooper_pool_boiling_htc_f32_u', true, [$pR, $roughnessUm, $molarMass, $heatFlux]);
    }

    /** Call `rm_fluid_twophase_chen_enhancement_factor_u`. */
    public static function chenEnhancementFactorMeasured(Measured $xTt): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_chen_enhancement_factor_u', false, [$xTt]);
    }

    /** Call `rm_fluid_twophase_chen_enhancement_factor_f32_u`. */
    public static function chenEnhancementFactorMeasuredF32(Measured $xTt): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_chen_enhancement_factor_f32_u', true, [$xTt]);
    }

    /** Call `rm_fluid_twophase_chen_suppression_factor_u`. */
    public static function chenSuppressionFactorMeasured(Measured $reTp): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_chen_suppression_factor_u', false, [$reTp]);
    }

    /** Call `rm_fluid_twophase_chen_suppression_factor_f32_u`. */
    public static function chenSuppressionFactorMeasuredF32(Measured $reTp): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_chen_suppression_factor_f32_u', true, [$reTp]);
    }

    /** Call `rm_fluid_twophase_nusselt_vertical_condensation_htc_u`. */
    public static function nusseltVerticalCondensationHtcMeasured(Measured $rhoLiquid, Measured $rhoGas, Measured $muLiquid, Measured $kLiquid, Measured $hFg, Measured $g, Measured $length, Measured $deltaT): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_nusselt_vertical_condensation_htc_u', false, [$rhoLiquid, $rhoGas, $muLiquid, $kLiquid, $hFg, $g, $length, $deltaT]);
    }

    /** Call `rm_fluid_twophase_nusselt_vertical_condensation_htc_f32_u`. */
    public static function nusseltVerticalCondensationHtcMeasuredF32(Measured $rhoLiquid, Measured $rhoGas, Measured $muLiquid, Measured $kLiquid, Measured $hFg, Measured $g, Measured $length, Measured $deltaT): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_nusselt_vertical_condensation_htc_f32_u', true, [$rhoLiquid, $rhoGas, $muLiquid, $kLiquid, $hFg, $g, $length, $deltaT]);
    }

    /** Call `rm_fluid_twophase_shah_condensation_htc_u`. */
    public static function shahCondensationHtcMeasured(Measured $hLiquid, Measured $x, Measured $pR): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_shah_condensation_htc_u', false, [$hLiquid, $x, $pR]);
    }

    /** Call `rm_fluid_twophase_shah_condensation_htc_f32_u`. */
    public static function shahCondensationHtcMeasuredF32(Measured $hLiquid, Measured $x, Measured $pR): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_shah_condensation_htc_f32_u', true, [$hLiquid, $x, $pR]);
    }

    /** Call `rm_fluid_twophase_critical_pressure_ratio_leung_u`. */
    public static function criticalPressureRatioLeungMeasured(Measured $w): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_critical_pressure_ratio_leung_u', false, [$w]);
    }

    /** Call `rm_fluid_twophase_critical_pressure_ratio_leung_f32_u`. */
    public static function criticalPressureRatioLeungMeasuredF32(Measured $w): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_critical_pressure_ratio_leung_f32_u', true, [$w]);
    }

    /** Call `rm_fluid_twophase_critical_mass_flux_leung_u`. */
    public static function criticalMassFluxLeungMeasured(Measured $w, Measured $p0, Measured $rho0): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_critical_mass_flux_leung_u', false, [$w, $p0, $rho0]);
    }

    /** Call `rm_fluid_twophase_critical_mass_flux_leung_f32_u`. */
    public static function criticalMassFluxLeungMeasuredF32(Measured $w, Measured $p0, Measured $rho0): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_critical_mass_flux_leung_f32_u', true, [$w, $p0, $rho0]);
    }

    /** Call `rm_fluid_twophase_critical_slip_ratio_fauske_u`. */
    public static function criticalSlipRatioFauskeMeasured(Measured $rhoLiquid, Measured $rhoGas): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_critical_slip_ratio_fauske_u', false, [$rhoLiquid, $rhoGas]);
    }

    /** Call `rm_fluid_twophase_critical_slip_ratio_fauske_f32_u`. */
    public static function criticalSlipRatioFauskeMeasuredF32(Measured $rhoLiquid, Measured $rhoGas): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_critical_slip_ratio_fauske_f32_u', true, [$rhoLiquid, $rhoGas]);
    }

    /** Call `rm_fluid_twophase_critical_slip_ratio_moody_u`. */
    public static function criticalSlipRatioMoodyMeasured(Measured $rhoLiquid, Measured $rhoGas): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_critical_slip_ratio_moody_u', false, [$rhoLiquid, $rhoGas]);
    }

    /** Call `rm_fluid_twophase_critical_slip_ratio_moody_f32_u`. */
    public static function criticalSlipRatioMoodyMeasuredF32(Measured $rhoLiquid, Measured $rhoGas): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_critical_slip_ratio_moody_f32_u', true, [$rhoLiquid, $rhoGas]);
    }

    /** Call `rm_fluid_twophase_fitting_multiplier_homogeneous_u`. */
    public static function fittingMultiplierHomogeneousMeasured(Measured $x, Measured $rhoLiquid, Measured $rhoGas): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_fitting_multiplier_homogeneous_u', false, [$x, $rhoLiquid, $rhoGas]);
    }

    /** Call `rm_fluid_twophase_fitting_multiplier_homogeneous_f32_u`. */
    public static function fittingMultiplierHomogeneousMeasuredF32(Measured $x, Measured $rhoLiquid, Measured $rhoGas): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_fitting_multiplier_homogeneous_f32_u', true, [$x, $rhoLiquid, $rhoGas]);
    }

    /** Call `rm_fluid_twophase_fitting_multiplier_chisholm_u`. */
    public static function fittingMultiplierChisholmMeasured(Measured $x, Measured $rhoLiquid, Measured $rhoGas, Measured $b): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_fitting_multiplier_chisholm_u', false, [$x, $rhoLiquid, $rhoGas, $b]);
    }

    /** Call `rm_fluid_twophase_fitting_multiplier_chisholm_f32_u`. */
    public static function fittingMultiplierChisholmMeasuredF32(Measured $x, Measured $rhoLiquid, Measured $rhoGas, Measured $b): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_fitting_multiplier_chisholm_f32_u', true, [$x, $rhoLiquid, $rhoGas, $b]);
    }

    /** Call `rm_fluid_twophase_gronnerud_multiplier_u`. */
    public static function gronnerudMultiplierMeasured(Measured $x, MeasuredPhases $phases, Measured $massFlux, Measured $diameter, Measured $g): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_gronnerud_multiplier_u', false, [$x, $phases, $massFlux, $diameter, $g]);
    }

    /** Call `rm_fluid_twophase_gronnerud_multiplier_f32_u`. */
    public static function gronnerudMultiplierMeasuredF32(Measured $x, MeasuredPhases $phases, Measured $massFlux, Measured $diameter, Measured $g): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_gronnerud_multiplier_f32_u', true, [$x, $phases, $massFlux, $diameter, $g]);
    }

    /** Call `rm_fluid_twophase_gronnerud_gradient_u`. */
    public static function gronnerudGradientMeasured(Measured $x, MeasuredPhases $phases, Measured $dpLiquidOnly, Measured $massFlux, Measured $diameter, Measured $g): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_gronnerud_gradient_u', false, [$x, $phases, $dpLiquidOnly, $massFlux, $diameter, $g]);
    }

    /** Call `rm_fluid_twophase_gronnerud_gradient_f32_u`. */
    public static function gronnerudGradientMeasuredF32(Measured $x, MeasuredPhases $phases, Measured $dpLiquidOnly, Measured $massFlux, Measured $diameter, Measured $g): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_gronnerud_gradient_f32_u', true, [$x, $phases, $dpLiquidOnly, $massFlux, $diameter, $g]);
    }

    /** Call `rm_fluid_twophase_acceleration_pressure_change_u`. */
    public static function accelerationPressureChangeMeasured(Measured $massFlux, Measured $xIn, Measured $alphaIn, MeasuredPhases $phasesIn, Measured $xOut, Measured $alphaOut, MeasuredPhases $phasesOut): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_acceleration_pressure_change_u', false, [$massFlux, $xIn, $alphaIn, $phasesIn, $xOut, $alphaOut, $phasesOut]);
    }

    /** Call `rm_fluid_twophase_acceleration_pressure_change_f32_u`. */
    public static function accelerationPressureChangeMeasuredF32(Measured $massFlux, Measured $xIn, Measured $alphaIn, MeasuredPhases $phasesIn, Measured $xOut, Measured $alphaOut, MeasuredPhases $phasesOut): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_acceleration_pressure_change_f32_u', true, [$massFlux, $xIn, $alphaIn, $phasesIn, $xOut, $alphaOut, $phasesOut]);
    }

    /** Call `rm_fluid_twophase_homogeneous_acceleration_pressure_change_u`. */
    public static function homogeneousAccelerationPressureChangeMeasured(Measured $massFlux, Measured $xIn, MeasuredPhases $phasesIn, Measured $xOut, MeasuredPhases $phasesOut): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_homogeneous_acceleration_pressure_change_u', false, [$massFlux, $xIn, $phasesIn, $xOut, $phasesOut]);
    }

    /** Call `rm_fluid_twophase_homogeneous_acceleration_pressure_change_f32_u`. */
    public static function homogeneousAccelerationPressureChangeMeasuredF32(Measured $massFlux, Measured $xIn, MeasuredPhases $phasesIn, Measured $xOut, MeasuredPhases $phasesOut): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_homogeneous_acceleration_pressure_change_f32_u', true, [$massFlux, $xIn, $phasesIn, $xOut, $phasesOut]);
    }

    /** Call `rm_fluid_twophase_gregory_scott_void_fraction_u`. */
    public static function gregoryScottVoidFractionMeasured(Measured $x, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_gregory_scott_void_fraction_u', false, [$x, $phases]);
    }

    /** Call `rm_fluid_twophase_gregory_scott_void_fraction_f32_u`. */
    public static function gregoryScottVoidFractionMeasuredF32(Measured $x, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_gregory_scott_void_fraction_f32_u', true, [$x, $phases]);
    }

    /** Call `rm_fluid_twophase_nicklin_wilkes_davidson_void_fraction_u`. */
    public static function nicklinWilkesDavidsonVoidFractionMeasured(Measured $x, MeasuredPhases $phases, Measured $massFlux, Measured $diameter, Measured $g): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_nicklin_wilkes_davidson_void_fraction_u', false, [$x, $phases, $massFlux, $diameter, $g]);
    }

    /** Call `rm_fluid_twophase_nicklin_wilkes_davidson_void_fraction_f32_u`. */
    public static function nicklinWilkesDavidsonVoidFractionMeasuredF32(Measured $x, MeasuredPhases $phases, Measured $massFlux, Measured $diameter, Measured $g): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_nicklin_wilkes_davidson_void_fraction_f32_u', true, [$x, $phases, $massFlux, $diameter, $g]);
    }

    /** Call `rm_fluid_twophase_dix_void_fraction_u`. */
    public static function dixVoidFractionMeasured(Measured $x, MeasuredPhases $phases, Measured $sigma, Measured $massFlux, Measured $g): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_dix_void_fraction_u', false, [$x, $phases, $sigma, $massFlux, $g]);
    }

    /** Call `rm_fluid_twophase_dix_void_fraction_f32_u`. */
    public static function dixVoidFractionMeasuredF32(Measured $x, MeasuredPhases $phases, Measured $sigma, Measured $massFlux, Measured $g): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_dix_void_fraction_f32_u', true, [$x, $phases, $sigma, $massFlux, $g]);
    }

    /** Call `rm_fluid_twophase_rouhani_axelsson_2_void_fraction_u`. */
    public static function rouhaniAxelsson2VoidFractionMeasured(Measured $x, MeasuredPhases $phases, Measured $sigma, Measured $massFlux, Measured $diameter, Measured $g): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_rouhani_axelsson_2_void_fraction_u', false, [$x, $phases, $sigma, $massFlux, $diameter, $g]);
    }

    /** Call `rm_fluid_twophase_rouhani_axelsson_2_void_fraction_f32_u`. */
    public static function rouhaniAxelsson2VoidFractionMeasuredF32(Measured $x, MeasuredPhases $phases, Measured $sigma, Measured $massFlux, Measured $diameter, Measured $g): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_rouhani_axelsson_2_void_fraction_f32_u', true, [$x, $phases, $sigma, $massFlux, $diameter, $g]);
    }

    /** Call `rm_fluid_twophase_fauske_void_fraction_u`. */
    public static function fauskeVoidFractionMeasured(Measured $x, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_fauske_void_fraction_u', false, [$x, $phases]);
    }

    /** Call `rm_fluid_twophase_fauske_void_fraction_f32_u`. */
    public static function fauskeVoidFractionMeasuredF32(Measured $x, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_fauske_void_fraction_f32_u', true, [$x, $phases]);
    }

    /** Call `rm_fluid_twophase_huq_loth_void_fraction_u`. */
    public static function huqLothVoidFractionMeasured(Measured $x, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_huq_loth_void_fraction_u', false, [$x, $phases]);
    }

    /** Call `rm_fluid_twophase_huq_loth_void_fraction_f32_u`. */
    public static function huqLothVoidFractionMeasuredF32(Measured $x, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_huq_loth_void_fraction_f32_u', true, [$x, $phases]);
    }

    /** Call `rm_fluid_twophase_baroczy_void_fraction_u`. */
    public static function baroczyVoidFractionMeasured(Measured $x, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_baroczy_void_fraction_u', false, [$x, $phases]);
    }

    /** Call `rm_fluid_twophase_baroczy_void_fraction_f32_u`. */
    public static function baroczyVoidFractionMeasuredF32(Measured $x, MeasuredPhases $phases): MeasuredResult
    {
        return Native::measured('rm_fluid_twophase_baroczy_void_fraction_f32_u', true, [$x, $phases]);
    }
}
