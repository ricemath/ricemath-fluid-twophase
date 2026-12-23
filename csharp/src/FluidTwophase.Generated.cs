// Generated from capi/include/ricemath_fluidtwophase.h.
using System.Runtime.InteropServices;

namespace RiceMath.FluidTwophase;

/// <summary>The functions of the C library as static methods.</summary>
public static partial class FluidTwophase
{
    /// <summary>The constant ChisholmCTt of the C header.</summary>
    public const double ChisholmCTt = 20.0;

    /// <summary>The constant ChisholmCVt of the C header.</summary>
    public const double ChisholmCVt = 12.0;

    /// <summary>The constant ChisholmCTv of the C header.</summary>
    public const double ChisholmCTv = 10.0;

    /// <summary>The constant ChisholmCVv of the C header.</summary>
    public const double ChisholmCVv = 5.0;

    /// <summary>The constant SmithK of the C header.</summary>
    public const double SmithK = 0.4;

    /// <summary>Checks the four phase properties and packs them.</summary>
    public static Phases PhasesNew(double rhoLiquid, double rhoGas, double muLiquid, double muGas)
    {
        var detail = default(NativeDetail);
        int status = Native.PhasesNew(rhoLiquid, rhoGas, muLiquid, muGas, out Phases result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Checks the four phase properties and packs them.</summary>
    public static PhasesF32 PhasesNew(float rhoLiquid, float rhoGas, float muLiquid, float muGas)
    {
        var detail = default(NativeDetail);
        int status = Native.PhasesNewF32(rhoLiquid, rhoGas, muLiquid, muGas, out PhasesF32 result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function homogeneous_void_fraction.</summary>
    public static double HomogeneousVoidFraction(double x, Phases phases)
    {
        var detail = default(NativeDetail);
        int status = Native.HomogeneousVoidFraction(x, in phases, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function homogeneous_void_fraction_f32.</summary>
    public static float HomogeneousVoidFraction(float x, PhasesF32 phases)
    {
        var detail = default(NativeDetail);
        int status = Native.HomogeneousVoidFractionF32(x, in phases, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function homogeneous_density.</summary>
    public static double HomogeneousDensity(double x, Phases phases)
    {
        var detail = default(NativeDetail);
        int status = Native.HomogeneousDensity(x, in phases, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function homogeneous_density_f32.</summary>
    public static float HomogeneousDensity(float x, PhasesF32 phases)
    {
        var detail = default(NativeDetail);
        int status = Native.HomogeneousDensityF32(x, in phases, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function mcadams_viscosity.</summary>
    public static double McadamsViscosity(double x, Phases phases)
    {
        var detail = default(NativeDetail);
        int status = Native.McadamsViscosity(x, in phases, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function mcadams_viscosity_f32.</summary>
    public static float McadamsViscosity(float x, PhasesF32 phases)
    {
        var detail = default(NativeDetail);
        int status = Native.McadamsViscosityF32(x, in phases, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function lockhart_martinelli_xtt.</summary>
    public static double LockhartMartinelliXtt(double x, Phases phases)
    {
        var detail = default(NativeDetail);
        int status = Native.LockhartMartinelliXtt(x, in phases, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function lockhart_martinelli_xtt_f32.</summary>
    public static float LockhartMartinelliXtt(float x, PhasesF32 phases)
    {
        var detail = default(NativeDetail);
        int status = Native.LockhartMartinelliXttF32(x, in phases, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function slip_void_fraction.</summary>
    public static double SlipVoidFraction(double x, Phases phases, double slip)
    {
        var detail = default(NativeDetail);
        int status = Native.SlipVoidFraction(x, in phases, slip, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function slip_void_fraction_f32.</summary>
    public static float SlipVoidFraction(float x, PhasesF32 phases, float slip)
    {
        var detail = default(NativeDetail);
        int status = Native.SlipVoidFractionF32(x, in phases, slip, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function zivi_void_fraction.</summary>
    public static double ZiviVoidFraction(double x, Phases phases)
    {
        var detail = default(NativeDetail);
        int status = Native.ZiviVoidFraction(x, in phases, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function zivi_void_fraction_f32.</summary>
    public static float ZiviVoidFraction(float x, PhasesF32 phases)
    {
        var detail = default(NativeDetail);
        int status = Native.ZiviVoidFractionF32(x, in phases, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function chisholm_void_fraction.</summary>
    public static double ChisholmVoidFraction(double x, Phases phases)
    {
        var detail = default(NativeDetail);
        int status = Native.ChisholmVoidFraction(x, in phases, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function chisholm_void_fraction_f32.</summary>
    public static float ChisholmVoidFraction(float x, PhasesF32 phases)
    {
        var detail = default(NativeDetail);
        int status = Native.ChisholmVoidFractionF32(x, in phases, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function smith_void_fraction.</summary>
    public static double SmithVoidFraction(double x, Phases phases)
    {
        var detail = default(NativeDetail);
        int status = Native.SmithVoidFraction(x, in phases, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function smith_void_fraction_f32.</summary>
    public static float SmithVoidFraction(float x, PhasesF32 phases)
    {
        var detail = default(NativeDetail);
        int status = Native.SmithVoidFractionF32(x, in phases, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function armand_void_fraction.</summary>
    public static double ArmandVoidFraction(double x, Phases phases)
    {
        var detail = default(NativeDetail);
        int status = Native.ArmandVoidFraction(x, in phases, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function armand_void_fraction_f32.</summary>
    public static float ArmandVoidFraction(float x, PhasesF32 phases)
    {
        var detail = default(NativeDetail);
        int status = Native.ArmandVoidFractionF32(x, in phases, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function lockhart_martinelli_void_fraction.</summary>
    public static double LockhartMartinelliVoidFraction(double x, Phases phases)
    {
        var detail = default(NativeDetail);
        int status = Native.LockhartMartinelliVoidFraction(x, in phases, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function lockhart_martinelli_void_fraction_f32.</summary>
    public static float LockhartMartinelliVoidFraction(float x, PhasesF32 phases)
    {
        var detail = default(NativeDetail);
        int status = Native.LockhartMartinelliVoidFractionF32(x, in phases, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function martinelli_parameter.</summary>
    public static double MartinelliParameter(double dpLiquid, double dpGas)
    {
        var detail = default(NativeDetail);
        int status = Native.MartinelliParameter(dpLiquid, dpGas, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function martinelli_parameter_f32.</summary>
    public static float MartinelliParameter(float dpLiquid, float dpGas)
    {
        var detail = default(NativeDetail);
        int status = Native.MartinelliParameterF32(dpLiquid, dpGas, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function chisholm_liquid_multiplier.</summary>
    public static double ChisholmLiquidMultiplier(double martinelli, double c)
    {
        var detail = default(NativeDetail);
        int status = Native.ChisholmLiquidMultiplier(martinelli, c, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function chisholm_liquid_multiplier_f32.</summary>
    public static float ChisholmLiquidMultiplier(float martinelli, float c)
    {
        var detail = default(NativeDetail);
        int status = Native.ChisholmLiquidMultiplierF32(martinelli, c, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function chisholm_gas_multiplier.</summary>
    public static double ChisholmGasMultiplier(double martinelli, double c)
    {
        var detail = default(NativeDetail);
        int status = Native.ChisholmGasMultiplier(martinelli, c, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function chisholm_gas_multiplier_f32.</summary>
    public static float ChisholmGasMultiplier(float martinelli, float c)
    {
        var detail = default(NativeDetail);
        int status = Native.ChisholmGasMultiplierF32(martinelli, c, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function lockhart_martinelli_gradient.</summary>
    public static double LockhartMartinelliGradient(double dpLiquid, double dpGas, double c)
    {
        var detail = default(NativeDetail);
        int status = Native.LockhartMartinelliGradient(dpLiquid, dpGas, c, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function lockhart_martinelli_gradient_f32.</summary>
    public static float LockhartMartinelliGradient(float dpLiquid, float dpGas, float c)
    {
        var detail = default(NativeDetail);
        int status = Native.LockhartMartinelliGradientF32(dpLiquid, dpGas, c, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function equilibrium_quality.</summary>
    public static double EquilibriumQuality(double enthalpy, double hLiquid, double hGas)
    {
        var detail = default(NativeDetail);
        int status = Native.EquilibriumQuality(enthalpy, hLiquid, hGas, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function equilibrium_quality_f32.</summary>
    public static float EquilibriumQuality(float enthalpy, float hLiquid, float hGas)
    {
        var detail = default(NativeDetail);
        int status = Native.EquilibriumQualityF32(enthalpy, hLiquid, hGas, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function two_phase_froude_number.</summary>
    public static double TwoPhaseFroudeNumber(double massFlux, double density, double diameter, double g)
    {
        var detail = default(NativeDetail);
        int status = Native.TwoPhaseFroudeNumber(massFlux, density, diameter, g, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function two_phase_froude_number_f32.</summary>
    public static float TwoPhaseFroudeNumber(float massFlux, float density, float diameter, float g)
    {
        var detail = default(NativeDetail);
        int status = Native.TwoPhaseFroudeNumberF32(massFlux, density, diameter, g, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function two_phase_weber_number.</summary>
    public static double TwoPhaseWeberNumber(double massFlux, double density, double diameter, double sigma)
    {
        var detail = default(NativeDetail);
        int status = Native.TwoPhaseWeberNumber(massFlux, density, diameter, sigma, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function two_phase_weber_number_f32.</summary>
    public static float TwoPhaseWeberNumber(float massFlux, float density, float diameter, float sigma)
    {
        var detail = default(NativeDetail);
        int status = Native.TwoPhaseWeberNumberF32(massFlux, density, diameter, sigma, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function friction_gradient.</summary>
    public static double FrictionGradient(double darcyF, double massFlux, double diameter, double density)
    {
        var detail = default(NativeDetail);
        int status = Native.FrictionGradient(darcyF, massFlux, diameter, density, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function friction_gradient_f32.</summary>
    public static float FrictionGradient(float darcyF, float massFlux, float diameter, float density)
    {
        var detail = default(NativeDetail);
        int status = Native.FrictionGradientF32(darcyF, massFlux, diameter, density, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function muller_steinhagen_heck_gradient.</summary>
    public static double MullerSteinhagenHeckGradient(double x, double dpLiquidOnly, double dpGasOnly)
    {
        var detail = default(NativeDetail);
        int status = Native.MullerSteinhagenHeckGradient(x, dpLiquidOnly, dpGasOnly, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function muller_steinhagen_heck_gradient_f32.</summary>
    public static float MullerSteinhagenHeckGradient(float x, float dpLiquidOnly, float dpGasOnly)
    {
        var detail = default(NativeDetail);
        int status = Native.MullerSteinhagenHeckGradientF32(x, dpLiquidOnly, dpGasOnly, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function superficial_gas_velocity.</summary>
    public static double SuperficialGasVelocity(double x, Phases phases, double massFlux)
    {
        var detail = default(NativeDetail);
        int status = Native.SuperficialGasVelocity(x, in phases, massFlux, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function superficial_gas_velocity_f32.</summary>
    public static float SuperficialGasVelocity(float x, PhasesF32 phases, float massFlux)
    {
        var detail = default(NativeDetail);
        int status = Native.SuperficialGasVelocityF32(x, in phases, massFlux, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function superficial_liquid_velocity.</summary>
    public static double SuperficialLiquidVelocity(double x, Phases phases, double massFlux)
    {
        var detail = default(NativeDetail);
        int status = Native.SuperficialLiquidVelocity(x, in phases, massFlux, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function superficial_liquid_velocity_f32.</summary>
    public static float SuperficialLiquidVelocity(float x, PhasesF32 phases, float massFlux)
    {
        var detail = default(NativeDetail);
        int status = Native.SuperficialLiquidVelocityF32(x, in phases, massFlux, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function slip_quality.</summary>
    public static double SlipQuality(double alpha, Phases phases, double slip)
    {
        var detail = default(NativeDetail);
        int status = Native.SlipQuality(alpha, in phases, slip, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function slip_quality_f32.</summary>
    public static float SlipQuality(float alpha, PhasesF32 phases, float slip)
    {
        var detail = default(NativeDetail);
        int status = Native.SlipQualityF32(alpha, in phases, slip, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function slip_ratio.</summary>
    public static double SlipRatio(double x, double alpha, Phases phases)
    {
        var detail = default(NativeDetail);
        int status = Native.SlipRatio(x, alpha, in phases, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function slip_ratio_f32.</summary>
    public static float SlipRatio(float x, float alpha, PhasesF32 phases)
    {
        var detail = default(NativeDetail);
        int status = Native.SlipRatioF32(x, alpha, in phases, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function friedel_multiplier.</summary>
    public static double FriedelMultiplier(double x, Phases phases, double sigma, double massFlux, double diameter, double fLiquidOnly, double fGasOnly, double g)
    {
        var detail = default(NativeDetail);
        int status = Native.FriedelMultiplier(x, in phases, sigma, massFlux, diameter, fLiquidOnly, fGasOnly, g, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function friedel_multiplier_f32.</summary>
    public static float FriedelMultiplier(float x, PhasesF32 phases, float sigma, float massFlux, float diameter, float fLiquidOnly, float fGasOnly, float g)
    {
        var detail = default(NativeDetail);
        int status = Native.FriedelMultiplierF32(x, in phases, sigma, massFlux, diameter, fLiquidOnly, fGasOnly, g, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function void_weighted_density.</summary>
    public static double VoidWeightedDensity(double alpha, Phases phases)
    {
        var detail = default(NativeDetail);
        int status = Native.VoidWeightedDensity(alpha, in phases, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function void_weighted_density_f32.</summary>
    public static float VoidWeightedDensity(float alpha, PhasesF32 phases)
    {
        var detail = default(NativeDetail);
        int status = Native.VoidWeightedDensityF32(alpha, in phases, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function momentum_density.</summary>
    public static double MomentumDensity(double x, double alpha, Phases phases)
    {
        var detail = default(NativeDetail);
        int status = Native.MomentumDensity(x, alpha, in phases, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function momentum_density_f32.</summary>
    public static float MomentumDensity(float x, float alpha, PhasesF32 phases)
    {
        var detail = default(NativeDetail);
        int status = Native.MomentumDensityF32(x, alpha, in phases, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function hydrostatic_gradient.</summary>
    public static double HydrostaticGradient(double alpha, Phases phases, double g, double sinAngle)
    {
        var detail = default(NativeDetail);
        int status = Native.HydrostaticGradient(alpha, in phases, g, sinAngle, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function hydrostatic_gradient_f32.</summary>
    public static float HydrostaticGradient(float alpha, PhasesF32 phases, float g, float sinAngle)
    {
        var detail = default(NativeDetail);
        int status = Native.HydrostaticGradientF32(alpha, in phases, g, sinAngle, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function gas_velocity.</summary>
    public static double GasVelocity(double x, double alpha, Phases phases, double massFlux)
    {
        var detail = default(NativeDetail);
        int status = Native.GasVelocity(x, alpha, in phases, massFlux, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function gas_velocity_f32.</summary>
    public static float GasVelocity(float x, float alpha, PhasesF32 phases, float massFlux)
    {
        var detail = default(NativeDetail);
        int status = Native.GasVelocityF32(x, alpha, in phases, massFlux, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function liquid_velocity.</summary>
    public static double LiquidVelocity(double x, double alpha, Phases phases, double massFlux)
    {
        var detail = default(NativeDetail);
        int status = Native.LiquidVelocity(x, alpha, in phases, massFlux, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function liquid_velocity_f32.</summary>
    public static float LiquidVelocity(float x, float alpha, PhasesF32 phases, float massFlux)
    {
        var detail = default(NativeDetail);
        int status = Native.LiquidVelocityF32(x, alpha, in phases, massFlux, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function drift_flux_void_fraction.</summary>
    public static double DriftFluxVoidFraction(double x, Phases phases, double massFlux, double c0, double driftVelocity)
    {
        var detail = default(NativeDetail);
        int status = Native.DriftFluxVoidFraction(x, in phases, massFlux, c0, driftVelocity, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function drift_flux_void_fraction_f32.</summary>
    public static float DriftFluxVoidFraction(float x, PhasesF32 phases, float massFlux, float c0, float driftVelocity)
    {
        var detail = default(NativeDetail);
        int status = Native.DriftFluxVoidFractionF32(x, in phases, massFlux, c0, driftVelocity, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rouhani_axelsson_void_fraction.</summary>
    public static double RouhaniAxelssonVoidFraction(double x, Phases phases, double sigma, double massFlux, double g)
    {
        var detail = default(NativeDetail);
        int status = Native.RouhaniAxelssonVoidFraction(x, in phases, sigma, massFlux, g, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rouhani_axelsson_void_fraction_f32.</summary>
    public static float RouhaniAxelssonVoidFraction(float x, PhasesF32 phases, float sigma, float massFlux, float g)
    {
        var detail = default(NativeDetail);
        int status = Native.RouhaniAxelssonVoidFractionF32(x, in phases, sigma, massFlux, g, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function chisholm_b_coefficient.</summary>
    public static double ChisholmBCoefficient(double gamma, double massFlux)
    {
        var detail = default(NativeDetail);
        int status = Native.ChisholmBCoefficient(gamma, massFlux, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function chisholm_b_coefficient_f32.</summary>
    public static float ChisholmBCoefficient(float gamma, float massFlux)
    {
        var detail = default(NativeDetail);
        int status = Native.ChisholmBCoefficientF32(gamma, massFlux, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function chisholm_b_multiplier.</summary>
    public static double ChisholmBMultiplier(double x, double dpLiquidOnly, double dpGasOnly, double massFlux)
    {
        var detail = default(NativeDetail);
        int status = Native.ChisholmBMultiplier(x, dpLiquidOnly, dpGasOnly, massFlux, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function chisholm_b_multiplier_f32.</summary>
    public static float ChisholmBMultiplier(float x, float dpLiquidOnly, float dpGasOnly, float massFlux)
    {
        var detail = default(NativeDetail);
        int status = Native.ChisholmBMultiplierF32(x, dpLiquidOnly, dpGasOnly, massFlux, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function chisholm_b_gradient.</summary>
    public static double ChisholmBGradient(double x, double dpLiquidOnly, double dpGasOnly, double massFlux)
    {
        var detail = default(NativeDetail);
        int status = Native.ChisholmBGradient(x, dpLiquidOnly, dpGasOnly, massFlux, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function chisholm_b_gradient_f32.</summary>
    public static float ChisholmBGradient(float x, float dpLiquidOnly, float dpGasOnly, float massFlux)
    {
        var detail = default(NativeDetail);
        int status = Native.ChisholmBGradientF32(x, dpLiquidOnly, dpGasOnly, massFlux, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function drift_flux_quality.</summary>
    public static double DriftFluxQuality(double alpha, Phases phases, double massFlux, double c0, double driftVelocity)
    {
        var detail = default(NativeDetail);
        int status = Native.DriftFluxQuality(alpha, in phases, massFlux, c0, driftVelocity, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function drift_flux_quality_f32.</summary>
    public static float DriftFluxQuality(float alpha, PhasesF32 phases, float massFlux, float c0, float driftVelocity)
    {
        var detail = default(NativeDetail);
        int status = Native.DriftFluxQualityF32(alpha, in phases, massFlux, c0, driftVelocity, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function total_superficial_velocity.</summary>
    public static double TotalSuperficialVelocity(double x, Phases phases, double massFlux)
    {
        var detail = default(NativeDetail);
        int status = Native.TotalSuperficialVelocity(x, in phases, massFlux, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function total_superficial_velocity_f32.</summary>
    public static float TotalSuperficialVelocity(float x, PhasesF32 phases, float massFlux)
    {
        var detail = default(NativeDetail);
        int status = Native.TotalSuperficialVelocityF32(x, in phases, massFlux, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function thom_void_fraction.</summary>
    public static double ThomVoidFraction(double x, double gamma)
    {
        var detail = default(NativeDetail);
        int status = Native.ThomVoidFraction(x, gamma, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function thom_void_fraction_f32.</summary>
    public static float ThomVoidFraction(float x, float gamma)
    {
        var detail = default(NativeDetail);
        int status = Native.ThomVoidFractionF32(x, gamma, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function thom_boiling_superheat.</summary>
    public static double ThomBoilingSuperheat(double heatFlux, double pressure)
    {
        var detail = default(NativeDetail);
        int status = Native.ThomBoilingSuperheat(heatFlux, pressure, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function thom_boiling_superheat_f32.</summary>
    public static float ThomBoilingSuperheat(float heatFlux, float pressure)
    {
        var detail = default(NativeDetail);
        int status = Native.ThomBoilingSuperheatF32(heatFlux, pressure, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function cooper_pool_boiling_htc.</summary>
    public static double CooperPoolBoilingHtc(double pR, double roughnessUm, double molarMass, double heatFlux)
    {
        var detail = default(NativeDetail);
        int status = Native.CooperPoolBoilingHtc(pR, roughnessUm, molarMass, heatFlux, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function cooper_pool_boiling_htc_f32.</summary>
    public static float CooperPoolBoilingHtc(float pR, float roughnessUm, float molarMass, float heatFlux)
    {
        var detail = default(NativeDetail);
        int status = Native.CooperPoolBoilingHtcF32(pR, roughnessUm, molarMass, heatFlux, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function chen_enhancement_factor.</summary>
    public static double ChenEnhancementFactor(double xTt)
    {
        var detail = default(NativeDetail);
        int status = Native.ChenEnhancementFactor(xTt, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function chen_enhancement_factor_f32.</summary>
    public static float ChenEnhancementFactor(float xTt)
    {
        var detail = default(NativeDetail);
        int status = Native.ChenEnhancementFactorF32(xTt, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function chen_suppression_factor.</summary>
    public static double ChenSuppressionFactor(double reTp)
    {
        var detail = default(NativeDetail);
        int status = Native.ChenSuppressionFactor(reTp, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function chen_suppression_factor_f32.</summary>
    public static float ChenSuppressionFactor(float reTp)
    {
        var detail = default(NativeDetail);
        int status = Native.ChenSuppressionFactorF32(reTp, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function nusselt_vertical_condensation_htc.</summary>
    public static double NusseltVerticalCondensationHtc(double rhoLiquid, double rhoGas, double muLiquid, double kLiquid, double hFg, double g, double length, double deltaT)
    {
        var detail = default(NativeDetail);
        int status = Native.NusseltVerticalCondensationHtc(rhoLiquid, rhoGas, muLiquid, kLiquid, hFg, g, length, deltaT, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function nusselt_vertical_condensation_htc_f32.</summary>
    public static float NusseltVerticalCondensationHtc(float rhoLiquid, float rhoGas, float muLiquid, float kLiquid, float hFg, float g, float length, float deltaT)
    {
        var detail = default(NativeDetail);
        int status = Native.NusseltVerticalCondensationHtcF32(rhoLiquid, rhoGas, muLiquid, kLiquid, hFg, g, length, deltaT, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function shah_condensation_htc.</summary>
    public static double ShahCondensationHtc(double hLiquid, double x, double pR)
    {
        var detail = default(NativeDetail);
        int status = Native.ShahCondensationHtc(hLiquid, x, pR, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function shah_condensation_htc_f32.</summary>
    public static float ShahCondensationHtc(float hLiquid, float x, float pR)
    {
        var detail = default(NativeDetail);
        int status = Native.ShahCondensationHtcF32(hLiquid, x, pR, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function critical_pressure_ratio_leung.</summary>
    public static double CriticalPressureRatioLeung(double w)
    {
        var detail = default(NativeDetail);
        int status = Native.CriticalPressureRatioLeung(w, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function critical_pressure_ratio_leung_f32.</summary>
    public static float CriticalPressureRatioLeung(float w)
    {
        var detail = default(NativeDetail);
        int status = Native.CriticalPressureRatioLeungF32(w, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function critical_mass_flux_leung.</summary>
    public static double CriticalMassFluxLeung(double w, double p0, double rho0)
    {
        var detail = default(NativeDetail);
        int status = Native.CriticalMassFluxLeung(w, p0, rho0, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function critical_mass_flux_leung_f32.</summary>
    public static float CriticalMassFluxLeung(float w, float p0, float rho0)
    {
        var detail = default(NativeDetail);
        int status = Native.CriticalMassFluxLeungF32(w, p0, rho0, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function critical_slip_ratio_fauske.</summary>
    public static double CriticalSlipRatioFauske(double rhoLiquid, double rhoGas)
    {
        var detail = default(NativeDetail);
        int status = Native.CriticalSlipRatioFauske(rhoLiquid, rhoGas, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function critical_slip_ratio_fauske_f32.</summary>
    public static float CriticalSlipRatioFauske(float rhoLiquid, float rhoGas)
    {
        var detail = default(NativeDetail);
        int status = Native.CriticalSlipRatioFauskeF32(rhoLiquid, rhoGas, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function critical_slip_ratio_moody.</summary>
    public static double CriticalSlipRatioMoody(double rhoLiquid, double rhoGas)
    {
        var detail = default(NativeDetail);
        int status = Native.CriticalSlipRatioMoody(rhoLiquid, rhoGas, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function critical_slip_ratio_moody_f32.</summary>
    public static float CriticalSlipRatioMoody(float rhoLiquid, float rhoGas)
    {
        var detail = default(NativeDetail);
        int status = Native.CriticalSlipRatioMoodyF32(rhoLiquid, rhoGas, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function fitting_multiplier_homogeneous.</summary>
    public static double FittingMultiplierHomogeneous(double x, double rhoLiquid, double rhoGas)
    {
        var detail = default(NativeDetail);
        int status = Native.FittingMultiplierHomogeneous(x, rhoLiquid, rhoGas, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function fitting_multiplier_homogeneous_f32.</summary>
    public static float FittingMultiplierHomogeneous(float x, float rhoLiquid, float rhoGas)
    {
        var detail = default(NativeDetail);
        int status = Native.FittingMultiplierHomogeneousF32(x, rhoLiquid, rhoGas, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function fitting_multiplier_chisholm.</summary>
    public static double FittingMultiplierChisholm(double x, double rhoLiquid, double rhoGas, double b)
    {
        var detail = default(NativeDetail);
        int status = Native.FittingMultiplierChisholm(x, rhoLiquid, rhoGas, b, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function fitting_multiplier_chisholm_f32.</summary>
    public static float FittingMultiplierChisholm(float x, float rhoLiquid, float rhoGas, float b)
    {
        var detail = default(NativeDetail);
        int status = Native.FittingMultiplierChisholmF32(x, rhoLiquid, rhoGas, b, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function gronnerud_multiplier.</summary>
    public static double GronnerudMultiplier(double x, Phases phases, double massFlux, double diameter, double g)
    {
        var detail = default(NativeDetail);
        int status = Native.GronnerudMultiplier(x, in phases, massFlux, diameter, g, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function gronnerud_multiplier_f32.</summary>
    public static float GronnerudMultiplier(float x, PhasesF32 phases, float massFlux, float diameter, float g)
    {
        var detail = default(NativeDetail);
        int status = Native.GronnerudMultiplierF32(x, in phases, massFlux, diameter, g, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function gronnerud_gradient.</summary>
    public static double GronnerudGradient(double x, Phases phases, double dpLiquidOnly, double massFlux, double diameter, double g)
    {
        var detail = default(NativeDetail);
        int status = Native.GronnerudGradient(x, in phases, dpLiquidOnly, massFlux, diameter, g, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function gronnerud_gradient_f32.</summary>
    public static float GronnerudGradient(float x, PhasesF32 phases, float dpLiquidOnly, float massFlux, float diameter, float g)
    {
        var detail = default(NativeDetail);
        int status = Native.GronnerudGradientF32(x, in phases, dpLiquidOnly, massFlux, diameter, g, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function acceleration_pressure_change.</summary>
    public static double AccelerationPressureChange(double massFlux, double xIn, double alphaIn, Phases phasesIn, double xOut, double alphaOut, Phases phasesOut)
    {
        var detail = default(NativeDetail);
        int status = Native.AccelerationPressureChange(massFlux, xIn, alphaIn, in phasesIn, xOut, alphaOut, in phasesOut, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function acceleration_pressure_change_f32.</summary>
    public static float AccelerationPressureChange(float massFlux, float xIn, float alphaIn, PhasesF32 phasesIn, float xOut, float alphaOut, PhasesF32 phasesOut)
    {
        var detail = default(NativeDetail);
        int status = Native.AccelerationPressureChangeF32(massFlux, xIn, alphaIn, in phasesIn, xOut, alphaOut, in phasesOut, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function homogeneous_acceleration_pressure_change.</summary>
    public static double HomogeneousAccelerationPressureChange(double massFlux, double xIn, Phases phasesIn, double xOut, Phases phasesOut)
    {
        var detail = default(NativeDetail);
        int status = Native.HomogeneousAccelerationPressureChange(massFlux, xIn, in phasesIn, xOut, in phasesOut, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function homogeneous_acceleration_pressure_change_f32.</summary>
    public static float HomogeneousAccelerationPressureChange(float massFlux, float xIn, PhasesF32 phasesIn, float xOut, PhasesF32 phasesOut)
    {
        var detail = default(NativeDetail);
        int status = Native.HomogeneousAccelerationPressureChangeF32(massFlux, xIn, in phasesIn, xOut, in phasesOut, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function gregory_scott_void_fraction.</summary>
    public static double GregoryScottVoidFraction(double x, Phases phases)
    {
        var detail = default(NativeDetail);
        int status = Native.GregoryScottVoidFraction(x, in phases, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function gregory_scott_void_fraction_f32.</summary>
    public static float GregoryScottVoidFraction(float x, PhasesF32 phases)
    {
        var detail = default(NativeDetail);
        int status = Native.GregoryScottVoidFractionF32(x, in phases, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function nicklin_wilkes_davidson_void_fraction.</summary>
    public static double NicklinWilkesDavidsonVoidFraction(double x, Phases phases, double massFlux, double diameter, double g)
    {
        var detail = default(NativeDetail);
        int status = Native.NicklinWilkesDavidsonVoidFraction(x, in phases, massFlux, diameter, g, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function nicklin_wilkes_davidson_void_fraction_f32.</summary>
    public static float NicklinWilkesDavidsonVoidFraction(float x, PhasesF32 phases, float massFlux, float diameter, float g)
    {
        var detail = default(NativeDetail);
        int status = Native.NicklinWilkesDavidsonVoidFractionF32(x, in phases, massFlux, diameter, g, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function dix_void_fraction.</summary>
    public static double DixVoidFraction(double x, Phases phases, double sigma, double massFlux, double g)
    {
        var detail = default(NativeDetail);
        int status = Native.DixVoidFraction(x, in phases, sigma, massFlux, g, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function dix_void_fraction_f32.</summary>
    public static float DixVoidFraction(float x, PhasesF32 phases, float sigma, float massFlux, float g)
    {
        var detail = default(NativeDetail);
        int status = Native.DixVoidFractionF32(x, in phases, sigma, massFlux, g, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rouhani_axelsson_2_void_fraction.</summary>
    public static double RouhaniAxelsson2VoidFraction(double x, Phases phases, double sigma, double massFlux, double diameter, double g)
    {
        var detail = default(NativeDetail);
        int status = Native.RouhaniAxelsson2VoidFraction(x, in phases, sigma, massFlux, diameter, g, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function rouhani_axelsson_2_void_fraction_f32.</summary>
    public static float RouhaniAxelsson2VoidFraction(float x, PhasesF32 phases, float sigma, float massFlux, float diameter, float g)
    {
        var detail = default(NativeDetail);
        int status = Native.RouhaniAxelsson2VoidFractionF32(x, in phases, sigma, massFlux, diameter, g, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function fauske_void_fraction.</summary>
    public static double FauskeVoidFraction(double x, Phases phases)
    {
        var detail = default(NativeDetail);
        int status = Native.FauskeVoidFraction(x, in phases, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function fauske_void_fraction_f32.</summary>
    public static float FauskeVoidFraction(float x, PhasesF32 phases)
    {
        var detail = default(NativeDetail);
        int status = Native.FauskeVoidFractionF32(x, in phases, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function huq_loth_void_fraction.</summary>
    public static double HuqLothVoidFraction(double x, Phases phases)
    {
        var detail = default(NativeDetail);
        int status = Native.HuqLothVoidFraction(x, in phases, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function huq_loth_void_fraction_f32.</summary>
    public static float HuqLothVoidFraction(float x, PhasesF32 phases)
    {
        var detail = default(NativeDetail);
        int status = Native.HuqLothVoidFractionF32(x, in phases, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function baroczy_void_fraction.</summary>
    public static double BaroczyVoidFraction(double x, Phases phases)
    {
        var detail = default(NativeDetail);
        int status = Native.BaroczyVoidFraction(x, in phases, out double result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>Calls the C function baroczy_void_fraction_f32.</summary>
    public static float BaroczyVoidFraction(float x, PhasesF32 phases)
    {
        var detail = default(NativeDetail);
        int status = Native.BaroczyVoidFractionF32(x, in phases, out float result, ref detail);
        if (status != 0)
        {
            throw FluidTwophaseException.FromNative(status, in detail);
        }

        return result;
    }

    /// <summary>The version text of the C library.</summary>
    public static string Version() => Marshal.PtrToStringUTF8(Native.Version()) ?? string.Empty;
}
