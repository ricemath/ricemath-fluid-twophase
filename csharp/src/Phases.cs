using System.Runtime.InteropServices;

namespace RiceMath.FluidTwophase;

/// <summary>The densities (kg/m3) and viscosities (Pa s) of the liquid and the gas.</summary>
/// <param name="RhoLiquid">Liquid density, kg/m3.</param>
/// <param name="RhoGas">Gas density, kg/m3.</param>
/// <param name="MuLiquid">Liquid dynamic viscosity, Pa s.</param>
/// <param name="MuGas">Gas dynamic viscosity, Pa s.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Phases(double RhoLiquid, double RhoGas, double MuLiquid, double MuGas);

/// <summary>The single precision form of <see cref="Phases"/>.</summary>
/// <param name="RhoLiquid">Liquid density, kg/m3.</param>
/// <param name="RhoGas">Gas density, kg/m3.</param>
/// <param name="MuLiquid">Liquid dynamic viscosity, Pa s.</param>
/// <param name="MuGas">Gas dynamic viscosity, Pa s.</param>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct PhasesF32(float RhoLiquid, float RhoGas, float MuLiquid, float MuGas);
