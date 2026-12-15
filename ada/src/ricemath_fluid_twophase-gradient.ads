with Ricemath_Fluid_Twophase.Checks;
--  SPARK_Mode is Off: gradients use IEEE floating-point arithmetic.

generic
   type Real is digits <>;
   with package Properties is new Ricemath_Fluid_Twophase.Phases (Real);
package Ricemath_Fluid_Twophase.Gradient with SPARK_Mode => Off is
   package Validation is new Checks (Real);
   subtype Result is Validation.Result;
   --  dp/dz = f*G*(G/rho)/(2*D), Pa/m for SI inputs (src/gradient.rs).
   --  Invalid_Input: darcy_f (> 0), mass_flux (>= 0), diameter, density (> 0).
   --  No_Value: nonfinite result.
   function Friction_Gradient
     (Darcy_F, Mass_Flux, Diameter, Density : Real) return Result;
   --  dp = (a+2*(b-a)*x)*cbrt(1-x)+b*x^3, Pa/m; a, b are the liquid-only
   --  and gas-only gradients. Invalid_Input: x in [0,1], dp_liquid_only >= 0,
   --  dp_gas_only >= 0. No_Value: nonfinite result.
   function Muller_Steinhagen_Heck_Gradient
     (X, Dp_Liquid_Only, Dp_Gas_Only : Real) return Result;
   --  phi_gd = 1+dp_fr*(ratio-1), no unit; Fr = (G/rho_l)^2/(g*D).
   --  Invalid_Input: x in [0,1], then mass_flux, diameter, g (> 0).
   --  No_Value: nonfinite result.
   function Gronnerud_Multiplier
     (X : Real; Ph : Properties.Phases; Mass_Flux, Diameter, G : Real)
      return Result;
   --  dp = phi_gd*dp_liquid_only, Pa/m. Invalid_Input: x, dp_liquid_only
   --  (>= 0), then the inputs of Gronnerud_Multiplier. No_Value: nonfinite.
   function Gronnerud_Gradient
     (X                                      : Real;
      Ph                                     : Properties.Phases;
      Dp_Liquid_Only, Mass_Flux, Diameter, G : Real) return Result;
end Ricemath_Fluid_Twophase.Gradient;
