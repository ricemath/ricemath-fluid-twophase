with Ricemath_Fluid_Twophase.Checks;
--  SPARK_Mode is Off: correlations use IEEE floating-point arithmetic.

generic
   type Real is digits <>;
package Ricemath_Fluid_Twophase.Boiling_Condensation with SPARK_Mode => Off is
   package Validation is new Checks (Real);
   subtype Result is Validation.Result;
   function Thom_Void_Fraction
     (X, Gamma : Real) return Result;
   function Thom_Boiling_Superheat
     (Heat_Flux, Pressure : Real) return Result;
   function Cooper_Pool_Boiling_Htc
     (P_R, Roughness_Um, Molar_Mass, Heat_Flux : Real) return Result;
   function Chen_Enhancement_Factor
     (X_Tt : Real) return Result;
   function Chen_Suppression_Factor
     (Re_Tp : Real) return Result;
   function Nusselt_Vertical_Condensation_Htc
     (Rho_Liquid, Rho_Gas, Mu_Liquid, K_Liquid, H_Fg, G, Length, Delta_T : Real) return Result;
   function Shah_Condensation_Htc
     (H_Liquid, X, P_R : Real) return Result;
end Ricemath_Fluid_Twophase.Boiling_Condensation;
