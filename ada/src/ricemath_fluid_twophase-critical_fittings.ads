with Ricemath_Fluid_Twophase.Measured;
with Ricemath_Fluid_Twophase.Checks;
--  SPARK_Mode is Off: correlations use IEEE floating-point arithmetic.

generic
   type Real is digits <>;
package Ricemath_Fluid_Twophase.Critical_Fittings with SPARK_Mode => Off is
   package Validation is new Checks (Real);
   subtype Result is Validation.Result;
   function Critical_Pressure_Ratio_Leung (W : Real) return Result;
   function Critical_Mass_Flux_Leung (W, P0, Rho0 : Real) return Result;
   function Critical_Slip_Ratio_Fauske
     (Rho_Liquid, Rho_Gas : Real) return Result;
   function Critical_Slip_Ratio_Moody
     (Rho_Liquid, Rho_Gas : Real) return Result;
   function Fitting_Multiplier_Homogeneous
     (X, Rho_Liquid, Rho_Gas : Real) return Result;
   function Fitting_Multiplier_Chisholm
     (X, Rho_Liquid, Rho_Gas, B : Real) return Result;
   --  Measured overloads: inputs with a standard deviation, in the order of
   --  the plain call (each phases value as rho_liquid, rho_gas, mu_liquid,
   --  mu_gas). Correlation is identity unless given (N x N, row-major).
   --  The C _propagate export does the work; the plain functions do not change.
   package M renames Ricemath_Fluid_Twophase.Measured;
   subtype Measured_Phases is M.Measured_Phases;

   function Critical_Mass_Flux_Leung
     (W : M.Measured; P0 : M.Measured; Rho0 : M.Measured) return M.Outcome;
   function Critical_Mass_Flux_Leung
     (W           : M.Measured;
      P0          : M.Measured;
      Rho0        : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome;
   function Critical_Pressure_Ratio_Leung (W : M.Measured) return M.Outcome;
   function Critical_Pressure_Ratio_Leung
     (W : M.Measured; Correlation : M.Correlation_Matrix) return M.Outcome;
   function Critical_Slip_Ratio_Fauske
     (Rho_Liquid : M.Measured; Rho_Gas : M.Measured) return M.Outcome;
   function Critical_Slip_Ratio_Fauske
     (Rho_Liquid  : M.Measured;
      Rho_Gas     : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome;
   function Critical_Slip_Ratio_Moody
     (Rho_Liquid : M.Measured; Rho_Gas : M.Measured) return M.Outcome;
   function Critical_Slip_Ratio_Moody
     (Rho_Liquid  : M.Measured;
      Rho_Gas     : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome;
   function Fitting_Multiplier_Chisholm
     (X          : M.Measured;
      Rho_Liquid : M.Measured;
      Rho_Gas    : M.Measured;
      B          : M.Measured) return M.Outcome;
   function Fitting_Multiplier_Chisholm
     (X           : M.Measured;
      Rho_Liquid  : M.Measured;
      Rho_Gas     : M.Measured;
      B           : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome;
   function Fitting_Multiplier_Homogeneous
     (X : M.Measured; Rho_Liquid : M.Measured; Rho_Gas : M.Measured)
      return M.Outcome;
   function Fitting_Multiplier_Homogeneous
     (X           : M.Measured;
      Rho_Liquid  : M.Measured;
      Rho_Gas     : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome;
end Ricemath_Fluid_Twophase.Critical_Fittings;
