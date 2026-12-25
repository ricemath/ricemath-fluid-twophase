with Ricemath_Fluid_Twophase.Measured;
with Ricemath_Fluid_Twophase.Checks;
--  SPARK_Mode is Off: gradients use IEEE floating-point arithmetic.

generic
   type Real is digits <>;
   with package Properties is new Ricemath_Fluid_Twophase.Phases (Real);
package Ricemath_Fluid_Twophase.Gradient with SPARK_Mode => Off is
   package Validation is new Checks (Real);
   subtype Result is Validation.Result;
   --  dp/dz = f*G*(G/rho)/(2*D), Pa/m. Errors: darcy_f, diameter, density
   --  (> 0), mass_flux (>= 0), nonfinite.
   function Friction_Gradient
     (Darcy_F, Mass_Flux, Diameter, Density : Real) return Result;
   --  dp = (a+2*(b-a)*x)*cbrt(1-x)+b*x^3, Pa/m; a, b: liquid-only, gas-only.
   --  Errors: x in [0,1], dp_liquid_only >= 0, dp_gas_only >= 0, nonfinite.
   function Muller_Steinhagen_Heck_Gradient
     (X, Dp_Liquid_Only, Dp_Gas_Only : Real) return Result;
   --  phi_gd = 1+dp_fr*(ratio-1), no unit; Fr = (G/rho_l)^2/(g*D).
   --  Errors: x in [0,1], mass_flux, diameter, g (> 0), nonfinite.
   function Gronnerud_Multiplier
     (X : Real; Ph : Properties.Phases; Mass_Flux, Diameter, G : Real)
      return Result;
   --  dp = phi_gd*dp_liquid_only, Pa/m. Errors: x, dp_liquid_only (>= 0),
   --  then those of Gronnerud_Multiplier.
   function Gronnerud_Gradient
     (X                                      : Real;
      Ph                                     : Properties.Phases;
      Dp_Liquid_Only, Mass_Flux, Diameter, G : Real) return Result;
   --  Measured overloads: inputs with a standard deviation, in the order of
   --  the plain call (each phases value as rho_liquid, rho_gas, mu_liquid,
   --  mu_gas). Correlation is identity unless given (N x N, row-major).
   --  The C _propagate export does the work; the plain functions do not change.
   package M renames Ricemath_Fluid_Twophase.Measured;
   subtype Measured_Phases is M.Measured_Phases;

   function Friction_Gradient
     (Darcy_F   : M.Measured;
      Mass_Flux : M.Measured;
      Diameter  : M.Measured;
      Density   : M.Measured) return M.Outcome;
   function Friction_Gradient
     (Darcy_F     : M.Measured;
      Mass_Flux   : M.Measured;
      Diameter    : M.Measured;
      Density     : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome;
   function Gronnerud_Gradient
     (X              : M.Measured;
      Ph             : Measured_Phases;
      Dp_Liquid_Only : M.Measured;
      Mass_Flux      : M.Measured;
      Diameter       : M.Measured;
      G              : M.Measured) return M.Outcome;
   function Gronnerud_Gradient
     (X              : M.Measured;
      Ph             : Measured_Phases;
      Dp_Liquid_Only : M.Measured;
      Mass_Flux      : M.Measured;
      Diameter       : M.Measured;
      G              : M.Measured;
      Correlation    : M.Correlation_Matrix) return M.Outcome;
   function Gronnerud_Multiplier
     (X         : M.Measured;
      Ph        : Measured_Phases;
      Mass_Flux : M.Measured;
      Diameter  : M.Measured;
      G         : M.Measured) return M.Outcome;
   function Gronnerud_Multiplier
     (X           : M.Measured;
      Ph          : Measured_Phases;
      Mass_Flux   : M.Measured;
      Diameter    : M.Measured;
      G           : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome;
   function Muller_Steinhagen_Heck_Gradient
     (X              : M.Measured;
      Dp_Liquid_Only : M.Measured;
      Dp_Gas_Only    : M.Measured) return M.Outcome;
   function Muller_Steinhagen_Heck_Gradient
     (X              : M.Measured;
      Dp_Liquid_Only : M.Measured;
      Dp_Gas_Only    : M.Measured;
      Correlation    : M.Correlation_Matrix) return M.Outcome;
end Ricemath_Fluid_Twophase.Gradient;
