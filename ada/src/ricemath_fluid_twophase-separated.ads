with Ricemath_Fluid_Twophase.Checks;
--  SPARK_Mode is Off: separated-flow functions use IEEE floating-point arithmetic.

generic
   type Real is digits <>;
   with package Properties is new Ricemath_Fluid_Twophase.Phases (Real);
package Ricemath_Fluid_Twophase.Separated with SPARK_Mode => Off is
   package Validation is new Checks (Real);
   subtype Result is Validation.Result;
   --  rho = alpha*rho_gas+(1-alpha)*rho_liquid, kg/m^3 for SI phases.
   --  Invalid_Input: alpha in [0,1]. No_Value: nonfinite result.
   function Void_Weighted_Density
     (Alpha : Real; Ph : Properties.Phases) return Result;
   --  rho = 1/(x^2/(alpha*rho_g)+(1-x)^2/((1-alpha)*rho_l)), kg/m^3.
   --  Invalid_Input: x in [0,1], alpha in (0,1). No_Value: nonfinite result.
   function Momentum_Density
     (X, Alpha : Real; Ph : Properties.Phases) return Result;
   --  dp = G*(G/rho_out)-G*(G/rho_in), Pa; momentum densities.
   --  Invalid_Input: mass_flux (> 0), x_in, alpha_in, x_out, alpha_out.
   --  No_Value: nonfinite density or result.
   function Acceleration_Pressure_Change
     (Mass_Flux, X_In, Alpha_In : Real;
      Ph_In                     : Properties.Phases;
      X_Out, Alpha_Out          : Real;
      Ph_Out                    : Properties.Phases) return Result;
   --  As above with homogeneous densities. Invalid_Input: mass_flux (> 0),
   --  x_in, x_out. No_Value: nonfinite density or result.
   function Homogeneous_Acceleration_Pressure_Change
     (Mass_Flux, X_In : Real;
      Ph_In           : Properties.Phases;
      X_Out           : Real;
      Ph_Out          : Properties.Phases) return Result;
   --  dp/dz = (alpha*rho_g+(1-alpha)*rho_l)*g*sin_angle, Pa/m.
   --  Invalid_Input: alpha in [0,1], g (> 0), sin_angle in [-1,1].
   --  No_Value: nonfinite result.
   function Hydrostatic_Gradient
     (Alpha : Real; Ph : Properties.Phases; G, Sin_Angle : Real) return Result;
   --  u_g = G*x/(rho_g*alpha), m/s. Invalid_Input: x in [0,1], alpha in
   --  (0,1), mass_flux >= 0. No_Value: nonfinite result.
   function Gas_Velocity
     (X, Alpha : Real; Ph : Properties.Phases; Mass_Flux : Real) return Result;
   --  u_l = G*(1-x)/(rho_l*(1-alpha)), m/s. Errors as Gas_Velocity.
   function Liquid_Velocity
     (X, Alpha : Real; Ph : Properties.Phases; Mass_Flux : Real) return Result;
end Ricemath_Fluid_Twophase.Separated;
