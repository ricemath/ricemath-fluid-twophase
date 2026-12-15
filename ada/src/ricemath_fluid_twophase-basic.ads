with Ricemath_Fluid_Twophase.Checks;
--  SPARK_Mode is Off: correlations use IEEE floating-point arithmetic.

generic
   type Real is digits <>;
   with package Properties is new Ricemath_Fluid_Twophase.Phases (Real);
package Ricemath_Fluid_Twophase.Basic with SPARK_Mode => Off is
   package Validation is new Checks (Real);
   subtype Result is Validation.Result;
   --  Supply phases from Properties.New_Phases to all functions.

   --  alpha = x*rho_liquid / (x*rho_liquid + slip*(1-x)*rho_gas).
   --  Dimensionless. Invalid_Input: x outside [0,1] or nonfinite, then
   --  slip nonfinite or not positive. Densities use one consistent unit.
   function Slip_Void_Fraction
     (X : Real; Ph : Properties.Phases; Slip : Real) return Result;

   --  alpha = x*rho_liquid / (x*rho_liquid + (1-x)*rho_gas).
   --  Dimensionless. Invalid_Input: x nonfinite or outside [0,1].
   function Homogeneous_Void_Fraction
     (X : Real; Ph : Properties.Phases) return Result;

   --  rho = rho_gas / (x + (1-x)*(rho_gas/rho_liquid)).
   --  Density unit of Ph, e.g. kg/m^3. Invalid_Input: x nonfinite or outside [0,1].
   function Homogeneous_Density
     (X : Real; Ph : Properties.Phases) return Result;

   --  mu = mu_gas / (x + (1-x)*(mu_gas/mu_liquid)).
   --  Viscosity unit of Ph, e.g. Pa s. Invalid_Input: x nonfinite or outside [0,1].
   function Mcadams_Viscosity (X : Real; Ph : Properties.Phases) return Result;

   --  Xtt = ((1-x)/x)^0.9 * sqrt(rho_gas/rho_liquid) * (mu_liquid/mu_gas)^0.1.
   --  Dimensionless. Invalid_Input: x nonfinite or outside [0,1].
   --  No_Value: result nonfinite, including x = 0 and overflow.
   function Lockhart_Martinelli_Xtt
     (X : Real; Ph : Properties.Phases) return Result;
end Ricemath_Fluid_Twophase.Basic;
