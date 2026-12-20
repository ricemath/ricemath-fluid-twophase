with Ricemath_Fluid_Twophase.Checks;
--  SPARK_Mode is Off: correlations use IEEE floating-point arithmetic.

generic
   type Real is digits <>;
package Ricemath_Fluid_Twophase.Critical_Fittings with SPARK_Mode => Off is
   package Validation is new Checks (Real);
   subtype Result is Validation.Result;
   function Critical_Pressure_Ratio_Leung
     (W : Real) return Result;
   function Critical_Mass_Flux_Leung
     (W, P0, Rho0 : Real) return Result;
   function Critical_Slip_Ratio_Fauske
     (Rho_Liquid, Rho_Gas : Real) return Result;
   function Critical_Slip_Ratio_Moody
     (Rho_Liquid, Rho_Gas : Real) return Result;
   function Fitting_Multiplier_Homogeneous
     (X, Rho_Liquid, Rho_Gas : Real) return Result;
   function Fitting_Multiplier_Chisholm
     (X, Rho_Liquid, Rho_Gas, B : Real) return Result;
end Ricemath_Fluid_Twophase.Critical_Fittings;
