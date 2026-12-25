with Ricemath_Fluid_Twophase.Measured;
with Ricemath_Fluid_Twophase.Checks;
--  SPARK_Mode is Off: separated-flow functions use IEEE floating-point arithmetic.

generic
   type Real is digits <>;
   with package Properties is new Ricemath_Fluid_Twophase.Phases (Real);
package Ricemath_Fluid_Twophase.Separated with SPARK_Mode => Off is
   package Validation is new Checks (Real);
   subtype Result is Validation.Result;
   --  rho = alpha*rho_g+(1-alpha)*rho_l, kg/m^3. Errors: alpha in [0,1].
   function Void_Weighted_Density
     (Alpha : Real; Ph : Properties.Phases) return Result;
   --  rho = 1/(x^2/(alpha*rho_g)+(1-x)^2/((1-alpha)*rho_l)), kg/m^3.
   --  Errors: x in [0,1], alpha in (0,1), nonfinite.
   function Momentum_Density
     (X, Alpha : Real; Ph : Properties.Phases) return Result;
   --  dp = G*(G/rho_out)-G*(G/rho_in), Pa; momentum densities.
   --  Errors: mass_flux (> 0), x and alpha in and out, nonfinite.
   function Acceleration_Pressure_Change
     (Mass_Flux, X_In, Alpha_In : Real;
      Ph_In                     : Properties.Phases;
      X_Out, Alpha_Out          : Real;
      Ph_Out                    : Properties.Phases) return Result;
   --  As above, homogeneous densities. Errors: mass_flux (> 0), x_in, x_out.
   function Homogeneous_Acceleration_Pressure_Change
     (Mass_Flux, X_In : Real;
      Ph_In           : Properties.Phases;
      X_Out           : Real;
      Ph_Out          : Properties.Phases) return Result;
   --  dp/dz = (alpha*rho_g+(1-alpha)*rho_l)*g*sin_angle, Pa/m.
   --  Errors: alpha in [0,1], g (> 0), sin_angle in [-1,1], nonfinite.
   function Hydrostatic_Gradient
     (Alpha : Real; Ph : Properties.Phases; G, Sin_Angle : Real) return Result;
   --  u_g = G*x/(rho_g*alpha), m/s. Errors: x in [0,1], alpha in (0,1),
   --  mass_flux >= 0, nonfinite.
   function Gas_Velocity
     (X, Alpha : Real; Ph : Properties.Phases; Mass_Flux : Real) return Result;
   --  u_l = G*(1-x)/(rho_l*(1-alpha)), m/s. Errors as Gas_Velocity.
   function Liquid_Velocity
     (X, Alpha : Real; Ph : Properties.Phases; Mass_Flux : Real) return Result;
   --  Measured overloads: inputs with a standard deviation, in the order of
   --  the plain call (each phases value as rho_liquid, rho_gas, mu_liquid,
   --  mu_gas). Correlation is identity unless given (N x N, row-major).
   --  The C _propagate export does the work; the plain functions do not change.
   package M renames Ricemath_Fluid_Twophase.Measured;
   subtype Measured_Phases is M.Measured_Phases;

   function Acceleration_Pressure_Change
     (Mass_Flux : M.Measured;
      X_In      : M.Measured;
      Alpha_In  : M.Measured;
      Ph_In     : Measured_Phases;
      X_Out     : M.Measured;
      Alpha_Out : M.Measured;
      Ph_Out    : Measured_Phases) return M.Outcome;
   function Acceleration_Pressure_Change
     (Mass_Flux   : M.Measured;
      X_In        : M.Measured;
      Alpha_In    : M.Measured;
      Ph_In       : Measured_Phases;
      X_Out       : M.Measured;
      Alpha_Out   : M.Measured;
      Ph_Out      : Measured_Phases;
      Correlation : M.Correlation_Matrix) return M.Outcome;
   function Gas_Velocity
     (X         : M.Measured;
      Alpha     : M.Measured;
      Ph        : Measured_Phases;
      Mass_Flux : M.Measured) return M.Outcome;
   function Gas_Velocity
     (X           : M.Measured;
      Alpha       : M.Measured;
      Ph          : Measured_Phases;
      Mass_Flux   : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome;
   function Homogeneous_Acceleration_Pressure_Change
     (Mass_Flux : M.Measured;
      X_In      : M.Measured;
      Ph_In     : Measured_Phases;
      X_Out     : M.Measured;
      Ph_Out    : Measured_Phases) return M.Outcome;
   function Homogeneous_Acceleration_Pressure_Change
     (Mass_Flux   : M.Measured;
      X_In        : M.Measured;
      Ph_In       : Measured_Phases;
      X_Out       : M.Measured;
      Ph_Out      : Measured_Phases;
      Correlation : M.Correlation_Matrix) return M.Outcome;
   function Hydrostatic_Gradient
     (Alpha     : M.Measured;
      Ph        : Measured_Phases;
      G         : M.Measured;
      Sin_Angle : M.Measured) return M.Outcome;
   function Hydrostatic_Gradient
     (Alpha       : M.Measured;
      Ph          : Measured_Phases;
      G           : M.Measured;
      Sin_Angle   : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome;
   function Liquid_Velocity
     (X         : M.Measured;
      Alpha     : M.Measured;
      Ph        : Measured_Phases;
      Mass_Flux : M.Measured) return M.Outcome;
   function Liquid_Velocity
     (X           : M.Measured;
      Alpha       : M.Measured;
      Ph          : Measured_Phases;
      Mass_Flux   : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome;
   function Momentum_Density
     (X     : M.Measured;
      Alpha : M.Measured;
      Ph    : Measured_Phases) return M.Outcome;
   function Momentum_Density
     (X           : M.Measured;
      Alpha       : M.Measured;
      Ph          : Measured_Phases;
      Correlation : M.Correlation_Matrix) return M.Outcome;
   function Void_Weighted_Density
     (Alpha : M.Measured;
      Ph    : Measured_Phases) return M.Outcome;
   function Void_Weighted_Density
     (Alpha       : M.Measured;
      Ph          : Measured_Phases;
      Correlation : M.Correlation_Matrix) return M.Outcome;
end Ricemath_Fluid_Twophase.Separated;
