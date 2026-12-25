with Ricemath_Fluid_Twophase.Measured;
with Ricemath_Fluid_Twophase.Checks;
--  SPARK_Mode is Off: correlations use IEEE floating-point arithmetic.

generic
   type Real is digits <>;
package Ricemath_Fluid_Twophase.Chisholm with SPARK_Mode => Off is
   package Validation is new Checks (Real);
   subtype Result is Validation.Result;
   --  X = sqrt(dp_liquid)/sqrt(dp_gas), no unit; gradients share one unit.
   --  Invalid_Input: dp_liquid nonfinite/negative, then dp_gas nonfinite/nonpositive.
   --  The result is not checked for overflow, as in Rust.
   function Martinelli_Parameter (Dp_Liquid, Dp_Gas : Real) return Result;
   --  phi_l^2 = 1 + r*(c+r), r = 1/X, no unit.
   --  Invalid_Input: martinelli nonfinite/nonpositive, then c nonfinite/negative.
   --  No_Value: nonfinite result.
   function Chisholm_Liquid_Multiplier (Martinelli, C : Real) return Result;
   --  phi_g^2 = 1 + X*(c+X), no unit.
   --  Invalid_Input: martinelli then c, nonfinite/negative. No_Value: nonfinite result.
   function Chisholm_Gas_Multiplier (Martinelli, C : Real) return Result;
   --  dp = dp_liquid + c*sqrt(dp_liquid)*sqrt(dp_gas) + dp_gas, gradient units.
   --  Invalid_Input: dp_liquid, dp_gas, c, in order, nonfinite/negative.
   --  No_Value: nonfinite result.
   function Lockhart_Martinelli_Gradient
     (Dp_Liquid, Dp_Gas, C : Real) return Result;
   --  B: gamma<=9.5: 4.8, 2400/G, 55/sqrt(G) at G<=500, G<1900, else.
   --  9.5<gamma<=28: 520/gamma/sqrt(G) at G<=600, else 21/gamma.
   --  gamma>28: 15000/gamma/gamma/sqrt(G). B and gamma have no unit; G in kg/(m^2 s).
   --  Invalid_Input: gamma then mass_flux, nonfinite/nonpositive. No_Value: nonfinite B.
   function Chisholm_B_Coefficient (Gamma, Mass_Flux : Real) return Result;
   --  phi_lo^2 = 1 + (gamma^2-1)*(B*(x*(1-x))^0.875 + x^1.75), no unit.
   --  gamma = sqrt(dp_gas_only)/sqrt(dp_liquid_only); gradients share one unit.
   --  Invalid_Input: x nonfinite/outside [0,1], then dp_liquid_only, dp_gas_only,
   --  mass_flux nonfinite/nonpositive, in order. Flux in kg/(m^2 s).
   --  No_Value: nonfinite gamma, B or result. Returns 1 at x=0 or equal gradients.
   function Chisholm_B_Multiplier
     (X, Dp_Liquid_Only, Dp_Gas_Only, Mass_Flux : Real) return Result;
   --  dp = phi_lo^2 * dp_liquid_only, gradient units. Checks as B_Multiplier.
   --  Errors as B_Multiplier; No_Value also covers a nonfinite product.
   function Chisholm_B_Gradient
     (X, Dp_Liquid_Only, Dp_Gas_Only, Mass_Flux : Real) return Result;
   --  Measured overloads: inputs with a standard deviation, in the order of
   --  the plain call (each phases value as rho_liquid, rho_gas, mu_liquid,
   --  mu_gas). Correlation is identity unless given (N x N, row-major).
   --  The C _propagate export does the work; the plain functions do not change.
   package M renames Ricemath_Fluid_Twophase.Measured;
   subtype Measured_Phases is M.Measured_Phases;

   function Chisholm_B_Coefficient
     (Gamma : M.Measured; Mass_Flux : M.Measured) return M.Outcome;
   function Chisholm_B_Coefficient
     (Gamma       : M.Measured;
      Mass_Flux   : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome;
   function Chisholm_B_Gradient
     (X              : M.Measured;
      Dp_Liquid_Only : M.Measured;
      Dp_Gas_Only    : M.Measured;
      Mass_Flux      : M.Measured) return M.Outcome;
   function Chisholm_B_Gradient
     (X              : M.Measured;
      Dp_Liquid_Only : M.Measured;
      Dp_Gas_Only    : M.Measured;
      Mass_Flux      : M.Measured;
      Correlation    : M.Correlation_Matrix) return M.Outcome;
   function Chisholm_B_Multiplier
     (X              : M.Measured;
      Dp_Liquid_Only : M.Measured;
      Dp_Gas_Only    : M.Measured;
      Mass_Flux      : M.Measured) return M.Outcome;
   function Chisholm_B_Multiplier
     (X              : M.Measured;
      Dp_Liquid_Only : M.Measured;
      Dp_Gas_Only    : M.Measured;
      Mass_Flux      : M.Measured;
      Correlation    : M.Correlation_Matrix) return M.Outcome;
   function Chisholm_Gas_Multiplier
     (Martinelli : M.Measured; C : M.Measured) return M.Outcome;
   function Chisholm_Gas_Multiplier
     (Martinelli  : M.Measured;
      C           : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome;
   function Chisholm_Liquid_Multiplier
     (Martinelli : M.Measured; C : M.Measured) return M.Outcome;
   function Chisholm_Liquid_Multiplier
     (Martinelli  : M.Measured;
      C           : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome;
   function Lockhart_Martinelli_Gradient
     (Dp_Liquid : M.Measured;
      Dp_Gas    : M.Measured;
      C         : M.Measured) return M.Outcome;
   function Lockhart_Martinelli_Gradient
     (Dp_Liquid   : M.Measured;
      Dp_Gas      : M.Measured;
      C           : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome;
   function Martinelli_Parameter
     (Dp_Liquid : M.Measured;
      Dp_Gas    : M.Measured) return M.Outcome;
   function Martinelli_Parameter
     (Dp_Liquid   : M.Measured;
      Dp_Gas      : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome;
end Ricemath_Fluid_Twophase.Chisholm;
