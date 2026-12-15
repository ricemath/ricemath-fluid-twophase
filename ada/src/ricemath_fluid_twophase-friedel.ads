with Ricemath_Fluid_Twophase.Checks;
--  SPARK_Mode is Off: correlations use IEEE floating-point arithmetic.

generic
   type Real is digits <>;
   with package Properties is new Ricemath_Fluid_Twophase.Phases (Real);
package Ricemath_Fluid_Twophase.Friedel with SPARK_Mode => Off is
   package Validation is new Checks (Real);
   subtype Result is Validation.Result;
   --  phi_lo^2 = E + 3.24*F*H/(Fr^0.045*We^0.035), no unit (formula of src/friedel.rs).
   --  Sigma N/m, Mass_Flux kg/(m^2 s), Diameter m, G m/s^2; friction factors share a convention.
   --  Invalid_Input: x, then sigma, mass_flux, diameter, f_liquid_only, f_gas_only, g.
   --  No_Value: nonfinite result.
   function Friedel_Multiplier
     (X                                                        : Real;
      Ph                                                       :
        Properties.Phases;
      Sigma, Mass_Flux, Diameter, F_Liquid_Only, F_Gas_Only, G : Real)
      return Result;
   --  Fr = v*v/(g*D), v = G/rho, no unit. Invalid_Input: mass_flux (>= 0),
   --  then density, diameter, g (> 0). No_Value: nonfinite result.
   function Two_Phase_Froude_Number
     (Mass_Flux, Density, Diameter, G : Real) return Result;
   --  We = G*(G/rho)*D/sigma, no unit. Invalid_Input: mass_flux (>= 0),
   --  then density, diameter, sigma (> 0). No_Value: nonfinite result.
   function Two_Phase_Weber_Number
     (Mass_Flux, Density, Diameter, Sigma : Real) return Result;
end Ricemath_Fluid_Twophase.Friedel;
