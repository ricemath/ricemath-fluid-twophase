with Ricemath_Fluid_Twophase.Measured;
with Ricemath_Fluid_Twophase.Checks;
--  SPARK_Mode is Off: correlations use IEEE floating-point arithmetic.

generic
   type Real is digits <>;
package Ricemath_Fluid_Twophase.Boiling_Condensation with SPARK_Mode => Off is
   package Validation is new Checks (Real);
   subtype Result is Validation.Result;
   function Thom_Void_Fraction (X, Gamma : Real) return Result;
   function Thom_Boiling_Superheat (Heat_Flux, Pressure : Real) return Result;
   function Cooper_Pool_Boiling_Htc
     (P_R, Roughness_Um, Molar_Mass, Heat_Flux : Real) return Result;
   function Chen_Enhancement_Factor (X_Tt : Real) return Result;
   function Chen_Suppression_Factor (Re_Tp : Real) return Result;
   function Nusselt_Vertical_Condensation_Htc
     (Rho_Liquid, Rho_Gas, Mu_Liquid, K_Liquid, H_Fg, G, Length, Delta_T :
        Real) return Result;
   function Shah_Condensation_Htc (H_Liquid, X, P_R : Real) return Result;
   --  Measured overloads: inputs with a standard deviation, in the order of
   --  the plain call (each phases value as rho_liquid, rho_gas, mu_liquid,
   --  mu_gas). Correlation is identity unless given (N x N, row-major).
   --  The C _propagate export does the work; the plain functions do not change.
   package M renames Ricemath_Fluid_Twophase.Measured;
   subtype Measured_Phases is M.Measured_Phases;

   function Chen_Enhancement_Factor (X_Tt : M.Measured) return M.Outcome;
   function Chen_Enhancement_Factor
     (X_Tt : M.Measured; Correlation : M.Correlation_Matrix) return M.Outcome;
   function Chen_Suppression_Factor (Re_Tp : M.Measured) return M.Outcome;
   function Chen_Suppression_Factor
     (Re_Tp : M.Measured; Correlation : M.Correlation_Matrix) return M.Outcome;
   function Cooper_Pool_Boiling_Htc
     (P_R          : M.Measured;
      Roughness_Um : M.Measured;
      Molar_Mass   : M.Measured;
      Heat_Flux    : M.Measured) return M.Outcome;
   function Cooper_Pool_Boiling_Htc
     (P_R          : M.Measured;
      Roughness_Um : M.Measured;
      Molar_Mass   : M.Measured;
      Heat_Flux    : M.Measured;
      Correlation  : M.Correlation_Matrix) return M.Outcome;
   function Nusselt_Vertical_Condensation_Htc
     (Rho_Liquid : M.Measured;
      Rho_Gas    : M.Measured;
      Mu_Liquid  : M.Measured;
      K_Liquid   : M.Measured;
      H_Fg       : M.Measured;
      G          : M.Measured;
      Length     : M.Measured;
      Delta_T    : M.Measured) return M.Outcome;
   function Nusselt_Vertical_Condensation_Htc
     (Rho_Liquid  : M.Measured;
      Rho_Gas     : M.Measured;
      Mu_Liquid   : M.Measured;
      K_Liquid    : M.Measured;
      H_Fg        : M.Measured;
      G           : M.Measured;
      Length      : M.Measured;
      Delta_T     : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome;
   function Shah_Condensation_Htc
     (H_Liquid : M.Measured;
      X        : M.Measured;
      P_R      : M.Measured) return M.Outcome;
   function Shah_Condensation_Htc
     (H_Liquid    : M.Measured;
      X           : M.Measured;
      P_R         : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome;
   function Thom_Boiling_Superheat
     (Heat_Flux : M.Measured;
      Pressure  : M.Measured) return M.Outcome;
   function Thom_Boiling_Superheat
     (Heat_Flux   : M.Measured;
      Pressure    : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome;
   function Thom_Void_Fraction
     (X     : M.Measured;
      Gamma : M.Measured) return M.Outcome;
   function Thom_Void_Fraction
     (X           : M.Measured;
      Gamma       : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome;
end Ricemath_Fluid_Twophase.Boiling_Condensation;
