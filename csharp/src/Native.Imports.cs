// Generated from capi/include/ricemath_fluidtwophase.h. The P/Invoke layer is internal.
using System.Runtime.InteropServices;

namespace RiceMath.FluidTwophase;

internal static partial class Native
{
    private const string Lib = "ricemath_fluid_twophase_capi";

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_phases_new")]
    internal static partial int PhasesNew(double rhoLiquid, double rhoGas, double muLiquid, double muGas, out Phases result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_phases_new_f32")]
    internal static partial int PhasesNewF32(float rhoLiquid, float rhoGas, float muLiquid, float muGas, out PhasesF32 result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_homogeneous_void_fraction")]
    internal static partial int HomogeneousVoidFraction(double x, in Phases phases, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_homogeneous_void_fraction_f32")]
    internal static partial int HomogeneousVoidFractionF32(float x, in PhasesF32 phases, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_homogeneous_density")]
    internal static partial int HomogeneousDensity(double x, in Phases phases, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_homogeneous_density_f32")]
    internal static partial int HomogeneousDensityF32(float x, in PhasesF32 phases, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_mcadams_viscosity")]
    internal static partial int McadamsViscosity(double x, in Phases phases, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_mcadams_viscosity_f32")]
    internal static partial int McadamsViscosityF32(float x, in PhasesF32 phases, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_lockhart_martinelli_xtt")]
    internal static partial int LockhartMartinelliXtt(double x, in Phases phases, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_lockhart_martinelli_xtt_f32")]
    internal static partial int LockhartMartinelliXttF32(float x, in PhasesF32 phases, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_slip_void_fraction")]
    internal static partial int SlipVoidFraction(double x, in Phases phases, double slip, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_slip_void_fraction_f32")]
    internal static partial int SlipVoidFractionF32(float x, in PhasesF32 phases, float slip, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_zivi_void_fraction")]
    internal static partial int ZiviVoidFraction(double x, in Phases phases, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_zivi_void_fraction_f32")]
    internal static partial int ZiviVoidFractionF32(float x, in PhasesF32 phases, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_chisholm_void_fraction")]
    internal static partial int ChisholmVoidFraction(double x, in Phases phases, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_chisholm_void_fraction_f32")]
    internal static partial int ChisholmVoidFractionF32(float x, in PhasesF32 phases, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_smith_void_fraction")]
    internal static partial int SmithVoidFraction(double x, in Phases phases, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_smith_void_fraction_f32")]
    internal static partial int SmithVoidFractionF32(float x, in PhasesF32 phases, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_armand_void_fraction")]
    internal static partial int ArmandVoidFraction(double x, in Phases phases, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_armand_void_fraction_f32")]
    internal static partial int ArmandVoidFractionF32(float x, in PhasesF32 phases, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_lockhart_martinelli_void_fraction")]
    internal static partial int LockhartMartinelliVoidFraction(double x, in Phases phases, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_lockhart_martinelli_void_fraction_f32")]
    internal static partial int LockhartMartinelliVoidFractionF32(float x, in PhasesF32 phases, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_martinelli_parameter")]
    internal static partial int MartinelliParameter(double dpLiquid, double dpGas, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_martinelli_parameter_f32")]
    internal static partial int MartinelliParameterF32(float dpLiquid, float dpGas, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_chisholm_liquid_multiplier")]
    internal static partial int ChisholmLiquidMultiplier(double martinelli, double c, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_chisholm_liquid_multiplier_f32")]
    internal static partial int ChisholmLiquidMultiplierF32(float martinelli, float c, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_chisholm_gas_multiplier")]
    internal static partial int ChisholmGasMultiplier(double martinelli, double c, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_chisholm_gas_multiplier_f32")]
    internal static partial int ChisholmGasMultiplierF32(float martinelli, float c, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_lockhart_martinelli_gradient")]
    internal static partial int LockhartMartinelliGradient(double dpLiquid, double dpGas, double c, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_lockhart_martinelli_gradient_f32")]
    internal static partial int LockhartMartinelliGradientF32(float dpLiquid, float dpGas, float c, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_equilibrium_quality")]
    internal static partial int EquilibriumQuality(double enthalpy, double hLiquid, double hGas, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_equilibrium_quality_f32")]
    internal static partial int EquilibriumQualityF32(float enthalpy, float hLiquid, float hGas, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_two_phase_froude_number")]
    internal static partial int TwoPhaseFroudeNumber(double massFlux, double density, double diameter, double g, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_two_phase_froude_number_f32")]
    internal static partial int TwoPhaseFroudeNumberF32(float massFlux, float density, float diameter, float g, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_two_phase_weber_number")]
    internal static partial int TwoPhaseWeberNumber(double massFlux, double density, double diameter, double sigma, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_two_phase_weber_number_f32")]
    internal static partial int TwoPhaseWeberNumberF32(float massFlux, float density, float diameter, float sigma, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_friction_gradient")]
    internal static partial int FrictionGradient(double darcyF, double massFlux, double diameter, double density, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_friction_gradient_f32")]
    internal static partial int FrictionGradientF32(float darcyF, float massFlux, float diameter, float density, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_muller_steinhagen_heck_gradient")]
    internal static partial int MullerSteinhagenHeckGradient(double x, double dpLiquidOnly, double dpGasOnly, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_muller_steinhagen_heck_gradient_f32")]
    internal static partial int MullerSteinhagenHeckGradientF32(float x, float dpLiquidOnly, float dpGasOnly, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_superficial_gas_velocity")]
    internal static partial int SuperficialGasVelocity(double x, in Phases phases, double massFlux, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_superficial_gas_velocity_f32")]
    internal static partial int SuperficialGasVelocityF32(float x, in PhasesF32 phases, float massFlux, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_superficial_liquid_velocity")]
    internal static partial int SuperficialLiquidVelocity(double x, in Phases phases, double massFlux, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_superficial_liquid_velocity_f32")]
    internal static partial int SuperficialLiquidVelocityF32(float x, in PhasesF32 phases, float massFlux, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_slip_quality")]
    internal static partial int SlipQuality(double alpha, in Phases phases, double slip, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_slip_quality_f32")]
    internal static partial int SlipQualityF32(float alpha, in PhasesF32 phases, float slip, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_slip_ratio")]
    internal static partial int SlipRatio(double x, double alpha, in Phases phases, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_slip_ratio_f32")]
    internal static partial int SlipRatioF32(float x, float alpha, in PhasesF32 phases, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_friedel_multiplier")]
    internal static partial int FriedelMultiplier(double x, in Phases phases, double sigma, double massFlux, double diameter, double fLiquidOnly, double fGasOnly, double g, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_friedel_multiplier_f32")]
    internal static partial int FriedelMultiplierF32(float x, in PhasesF32 phases, float sigma, float massFlux, float diameter, float fLiquidOnly, float fGasOnly, float g, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_void_weighted_density")]
    internal static partial int VoidWeightedDensity(double alpha, in Phases phases, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_void_weighted_density_f32")]
    internal static partial int VoidWeightedDensityF32(float alpha, in PhasesF32 phases, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_momentum_density")]
    internal static partial int MomentumDensity(double x, double alpha, in Phases phases, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_momentum_density_f32")]
    internal static partial int MomentumDensityF32(float x, float alpha, in PhasesF32 phases, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_hydrostatic_gradient")]
    internal static partial int HydrostaticGradient(double alpha, in Phases phases, double g, double sinAngle, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_hydrostatic_gradient_f32")]
    internal static partial int HydrostaticGradientF32(float alpha, in PhasesF32 phases, float g, float sinAngle, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_gas_velocity")]
    internal static partial int GasVelocity(double x, double alpha, in Phases phases, double massFlux, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_gas_velocity_f32")]
    internal static partial int GasVelocityF32(float x, float alpha, in PhasesF32 phases, float massFlux, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_liquid_velocity")]
    internal static partial int LiquidVelocity(double x, double alpha, in Phases phases, double massFlux, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_liquid_velocity_f32")]
    internal static partial int LiquidVelocityF32(float x, float alpha, in PhasesF32 phases, float massFlux, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_drift_flux_void_fraction")]
    internal static partial int DriftFluxVoidFraction(double x, in Phases phases, double massFlux, double c0, double driftVelocity, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_drift_flux_void_fraction_f32")]
    internal static partial int DriftFluxVoidFractionF32(float x, in PhasesF32 phases, float massFlux, float c0, float driftVelocity, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_rouhani_axelsson_void_fraction")]
    internal static partial int RouhaniAxelssonVoidFraction(double x, in Phases phases, double sigma, double massFlux, double g, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_rouhani_axelsson_void_fraction_f32")]
    internal static partial int RouhaniAxelssonVoidFractionF32(float x, in PhasesF32 phases, float sigma, float massFlux, float g, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_chisholm_b_coefficient")]
    internal static partial int ChisholmBCoefficient(double gamma, double massFlux, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_chisholm_b_coefficient_f32")]
    internal static partial int ChisholmBCoefficientF32(float gamma, float massFlux, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_chisholm_b_multiplier")]
    internal static partial int ChisholmBMultiplier(double x, double dpLiquidOnly, double dpGasOnly, double massFlux, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_chisholm_b_multiplier_f32")]
    internal static partial int ChisholmBMultiplierF32(float x, float dpLiquidOnly, float dpGasOnly, float massFlux, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_chisholm_b_gradient")]
    internal static partial int ChisholmBGradient(double x, double dpLiquidOnly, double dpGasOnly, double massFlux, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_chisholm_b_gradient_f32")]
    internal static partial int ChisholmBGradientF32(float x, float dpLiquidOnly, float dpGasOnly, float massFlux, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_drift_flux_quality")]
    internal static partial int DriftFluxQuality(double alpha, in Phases phases, double massFlux, double c0, double driftVelocity, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_drift_flux_quality_f32")]
    internal static partial int DriftFluxQualityF32(float alpha, in PhasesF32 phases, float massFlux, float c0, float driftVelocity, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_total_superficial_velocity")]
    internal static partial int TotalSuperficialVelocity(double x, in Phases phases, double massFlux, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_total_superficial_velocity_f32")]
    internal static partial int TotalSuperficialVelocityF32(float x, in PhasesF32 phases, float massFlux, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_thom_void_fraction")]
    internal static partial int ThomVoidFraction(double x, double gamma, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_thom_void_fraction_f32")]
    internal static partial int ThomVoidFractionF32(float x, float gamma, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_thom_boiling_superheat")]
    internal static partial int ThomBoilingSuperheat(double heatFlux, double pressure, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_thom_boiling_superheat_f32")]
    internal static partial int ThomBoilingSuperheatF32(float heatFlux, float pressure, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_cooper_pool_boiling_htc")]
    internal static partial int CooperPoolBoilingHtc(double pR, double roughnessUm, double molarMass, double heatFlux, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_cooper_pool_boiling_htc_f32")]
    internal static partial int CooperPoolBoilingHtcF32(float pR, float roughnessUm, float molarMass, float heatFlux, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_chen_enhancement_factor")]
    internal static partial int ChenEnhancementFactor(double xTt, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_chen_enhancement_factor_f32")]
    internal static partial int ChenEnhancementFactorF32(float xTt, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_chen_suppression_factor")]
    internal static partial int ChenSuppressionFactor(double reTp, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_chen_suppression_factor_f32")]
    internal static partial int ChenSuppressionFactorF32(float reTp, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_nusselt_vertical_condensation_htc")]
    internal static partial int NusseltVerticalCondensationHtc(double rhoLiquid, double rhoGas, double muLiquid, double kLiquid, double hFg, double g, double length, double deltaT, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_nusselt_vertical_condensation_htc_f32")]
    internal static partial int NusseltVerticalCondensationHtcF32(float rhoLiquid, float rhoGas, float muLiquid, float kLiquid, float hFg, float g, float length, float deltaT, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_shah_condensation_htc")]
    internal static partial int ShahCondensationHtc(double hLiquid, double x, double pR, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_shah_condensation_htc_f32")]
    internal static partial int ShahCondensationHtcF32(float hLiquid, float x, float pR, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_critical_pressure_ratio_leung")]
    internal static partial int CriticalPressureRatioLeung(double w, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_critical_pressure_ratio_leung_f32")]
    internal static partial int CriticalPressureRatioLeungF32(float w, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_critical_mass_flux_leung")]
    internal static partial int CriticalMassFluxLeung(double w, double p0, double rho0, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_critical_mass_flux_leung_f32")]
    internal static partial int CriticalMassFluxLeungF32(float w, float p0, float rho0, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_critical_slip_ratio_fauske")]
    internal static partial int CriticalSlipRatioFauske(double rhoLiquid, double rhoGas, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_critical_slip_ratio_fauske_f32")]
    internal static partial int CriticalSlipRatioFauskeF32(float rhoLiquid, float rhoGas, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_critical_slip_ratio_moody")]
    internal static partial int CriticalSlipRatioMoody(double rhoLiquid, double rhoGas, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_critical_slip_ratio_moody_f32")]
    internal static partial int CriticalSlipRatioMoodyF32(float rhoLiquid, float rhoGas, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_fitting_multiplier_homogeneous")]
    internal static partial int FittingMultiplierHomogeneous(double x, double rhoLiquid, double rhoGas, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_fitting_multiplier_homogeneous_f32")]
    internal static partial int FittingMultiplierHomogeneousF32(float x, float rhoLiquid, float rhoGas, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_fitting_multiplier_chisholm")]
    internal static partial int FittingMultiplierChisholm(double x, double rhoLiquid, double rhoGas, double b, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_fitting_multiplier_chisholm_f32")]
    internal static partial int FittingMultiplierChisholmF32(float x, float rhoLiquid, float rhoGas, float b, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_gronnerud_multiplier")]
    internal static partial int GronnerudMultiplier(double x, in Phases phases, double massFlux, double diameter, double g, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_gronnerud_multiplier_f32")]
    internal static partial int GronnerudMultiplierF32(float x, in PhasesF32 phases, float massFlux, float diameter, float g, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_gronnerud_gradient")]
    internal static partial int GronnerudGradient(double x, in Phases phases, double dpLiquidOnly, double massFlux, double diameter, double g, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_gronnerud_gradient_f32")]
    internal static partial int GronnerudGradientF32(float x, in PhasesF32 phases, float dpLiquidOnly, float massFlux, float diameter, float g, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_acceleration_pressure_change")]
    internal static partial int AccelerationPressureChange(double massFlux, double xIn, double alphaIn, in Phases phasesIn, double xOut, double alphaOut, in Phases phasesOut, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_acceleration_pressure_change_f32")]
    internal static partial int AccelerationPressureChangeF32(float massFlux, float xIn, float alphaIn, in PhasesF32 phasesIn, float xOut, float alphaOut, in PhasesF32 phasesOut, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_homogeneous_acceleration_pressure_change")]
    internal static partial int HomogeneousAccelerationPressureChange(double massFlux, double xIn, in Phases phasesIn, double xOut, in Phases phasesOut, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_homogeneous_acceleration_pressure_change_f32")]
    internal static partial int HomogeneousAccelerationPressureChangeF32(float massFlux, float xIn, in PhasesF32 phasesIn, float xOut, in PhasesF32 phasesOut, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_gregory_scott_void_fraction")]
    internal static partial int GregoryScottVoidFraction(double x, in Phases phases, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_gregory_scott_void_fraction_f32")]
    internal static partial int GregoryScottVoidFractionF32(float x, in PhasesF32 phases, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction")]
    internal static partial int NicklinWilkesDavidsonVoidFraction(double x, in Phases phases, double massFlux, double diameter, double g, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction_f32")]
    internal static partial int NicklinWilkesDavidsonVoidFractionF32(float x, in PhasesF32 phases, float massFlux, float diameter, float g, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_dix_void_fraction")]
    internal static partial int DixVoidFraction(double x, in Phases phases, double sigma, double massFlux, double g, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_dix_void_fraction_f32")]
    internal static partial int DixVoidFractionF32(float x, in PhasesF32 phases, float sigma, float massFlux, float g, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_rouhani_axelsson_2_void_fraction")]
    internal static partial int RouhaniAxelsson2VoidFraction(double x, in Phases phases, double sigma, double massFlux, double diameter, double g, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_rouhani_axelsson_2_void_fraction_f32")]
    internal static partial int RouhaniAxelsson2VoidFractionF32(float x, in PhasesF32 phases, float sigma, float massFlux, float diameter, float g, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_fauske_void_fraction")]
    internal static partial int FauskeVoidFraction(double x, in Phases phases, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_fauske_void_fraction_f32")]
    internal static partial int FauskeVoidFractionF32(float x, in PhasesF32 phases, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_huq_loth_void_fraction")]
    internal static partial int HuqLothVoidFraction(double x, in Phases phases, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_huq_loth_void_fraction_f32")]
    internal static partial int HuqLothVoidFractionF32(float x, in PhasesF32 phases, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_baroczy_void_fraction")]
    internal static partial int BaroczyVoidFraction(double x, in Phases phases, out double result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_baroczy_void_fraction_f32")]
    internal static partial int BaroczyVoidFractionF32(float x, in PhasesF32 phases, out float result, ref NativeDetail detail);

    [LibraryImport(Lib, EntryPoint = "rm_fluidtwophase_version")]
    internal static partial nint Version();
}
