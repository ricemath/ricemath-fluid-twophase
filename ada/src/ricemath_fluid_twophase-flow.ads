with Ricemath_Fluid_Twophase.Measured;
with Ricemath_Fluid_Twophase.Checks;
--  SPARK_Mode is Off: flow functions use IEEE floating-point arithmetic.

generic
   type Real is digits <>;
   with package Properties is new Ricemath_Fluid_Twophase.Phases (Real);
package Ricemath_Fluid_Twophase.Flow with SPARK_Mode => Off is
   package Validation is new Checks (Real);
   subtype Result is Validation.Result;
   --  x = alpha*(c0*q+d)/(1-alpha*c0*p), q = rho_g/rho_l, p = 1-q, d = rho_g*v/G.
   --  alpha, x no unit; G kg/(m^2 s); v m/s; c0 >= 1 no unit.
   --  Invalid_Input: alpha, mass_flux, c0, drift_velocity, in order.
   --  No_Value: denominator <= 0, x nonfinite or x > 1.
   function Drift_Flux_Quality
     (Alpha                         : Real;
      Ph                            : Properties.Phases;
      Mass_Flux, C0, Drift_Velocity : Real) return Result;
   --  j = G*x/rho_gas + G*(1-x)/rho_liquid, m/s. Invalid_Input: x, mass_flux.
   --  No_Value: nonfinite result.
   function Total_Superficial_Velocity
     (X : Real; Ph : Properties.Phases; Mass_Flux : Real) return Result;
   --  j_g = G*x/rho_gas, m/s. Errors as Total_Superficial_Velocity.
   function Superficial_Gas_Velocity
     (X : Real; Ph : Properties.Phases; Mass_Flux : Real) return Result;
   --  j_l = G*(1-x)/rho_liquid, m/s. Errors as Total_Superficial_Velocity.
   function Superficial_Liquid_Velocity
     (X : Real; Ph : Properties.Phases; Mass_Flux : Real) return Result;
   --  x = (h-h_l)/(h_g-h_l), no unit; enthalpies share one unit.
   --  Invalid_Input: enthalpy, h_liquid, h_gas nonfinite, then h_gas <= h_liquid.
   --  No_Value: nonfinite result.
   function Equilibrium_Quality
     (Enthalpy, H_Liquid, H_Gas : Real) return Result;
   --  x = a/(a+(1-alpha)*rho_l), a = alpha*slip*rho_g, no unit.
   --  Invalid_Input: alpha, slip. No_Value: nonfinite result.
   function Slip_Quality
     (Alpha : Real; Ph : Properties.Phases; Slip : Real) return Result;
   --  S = x*(1-alpha)/((1-x)*alpha)*(rho_l/rho_g), no unit.
   --  Invalid_Input: x, alpha, each in (0,1) (open). No_Value: nonfinite result.
   function Slip_Ratio (X, Alpha : Real; Ph : Properties.Phases) return Result;
   --  Measured overloads: inputs with a standard deviation, in the order of
   --  the plain call (each phases value as rho_liquid, rho_gas, mu_liquid,
   --  mu_gas). Correlation is identity unless given (N x N, row-major).
   --  The C _propagate export does the work; the plain functions do not change.
   package M renames Ricemath_Fluid_Twophase.Measured;
   subtype Measured_Phases is M.Measured_Phases;

   function Drift_Flux_Quality
     (Alpha          : M.Measured;
      Ph             : Measured_Phases;
      Mass_Flux      : M.Measured;
      C0             : M.Measured;
      Drift_Velocity : M.Measured) return M.Outcome;
   function Drift_Flux_Quality
     (Alpha          : M.Measured;
      Ph             : Measured_Phases;
      Mass_Flux      : M.Measured;
      C0             : M.Measured;
      Drift_Velocity : M.Measured;
      Correlation    : M.Correlation_Matrix) return M.Outcome;
   function Equilibrium_Quality
     (Enthalpy : M.Measured; H_Liquid : M.Measured; H_Gas : M.Measured)
      return M.Outcome;
   function Equilibrium_Quality
     (Enthalpy    : M.Measured;
      H_Liquid    : M.Measured;
      H_Gas       : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome;
   function Slip_Quality
     (Alpha : M.Measured;
      Ph    : Measured_Phases;
      Slip  : M.Measured) return M.Outcome;
   function Slip_Quality
     (Alpha       : M.Measured;
      Ph          : Measured_Phases;
      Slip        : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome;
   function Slip_Ratio
     (X     : M.Measured;
      Alpha : M.Measured;
      Ph    : Measured_Phases) return M.Outcome;
   function Slip_Ratio
     (X           : M.Measured;
      Alpha       : M.Measured;
      Ph          : Measured_Phases;
      Correlation : M.Correlation_Matrix) return M.Outcome;
   function Superficial_Gas_Velocity
     (X         : M.Measured;
      Ph        : Measured_Phases;
      Mass_Flux : M.Measured) return M.Outcome;
   function Superficial_Gas_Velocity
     (X           : M.Measured;
      Ph          : Measured_Phases;
      Mass_Flux   : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome;
   function Superficial_Liquid_Velocity
     (X         : M.Measured;
      Ph        : Measured_Phases;
      Mass_Flux : M.Measured) return M.Outcome;
   function Superficial_Liquid_Velocity
     (X           : M.Measured;
      Ph          : Measured_Phases;
      Mass_Flux   : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome;
   function Total_Superficial_Velocity
     (X         : M.Measured;
      Ph        : Measured_Phases;
      Mass_Flux : M.Measured) return M.Outcome;
   function Total_Superficial_Velocity
     (X           : M.Measured;
      Ph          : Measured_Phases;
      Mass_Flux   : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome;
end Ricemath_Fluid_Twophase.Flow;
