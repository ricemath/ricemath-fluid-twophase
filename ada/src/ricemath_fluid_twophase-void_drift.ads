with Ricemath_Fluid_Twophase.Checks;
--  SPARK_Mode is Off: drift-flux functions use IEEE floating-point arithmetic.

generic
   type Real is digits <>;
   with package Properties is new Ricemath_Fluid_Twophase.Phases (Real);
package Ricemath_Fluid_Twophase.Void_Drift with SPARK_Mode => Off is
   package Validation is new Checks (Real);
   subtype Result is Validation.Result;
   --  alpha = x/(c0*(x+(1-x)*rho_gas/rho_liquid)+rho_gas*vgj/G), no unit.
   --  vgj in m/s, G in kg/(m^2 s). Errors: x in [0,1], mass_flux (> 0),
   --  c0 >= 1, drift_velocity >= 0, nonfinite result.
   function Drift_Flux_Void_Fraction
     (X : Real; Ph : Properties.Phases; Mass_Flux, C0, Drift_Velocity : Real)
      return Result;
   --  Drift flux with c0 = 1+0.12*(1-x), vgj = 1.18*(1-x)*(g*sigma*dr/rl/rl)^0.25.
   --  sigma in N/m, g in m/s^2. Errors: x in [0,1], sigma, mass_flux, g (> 0).
   function Rouhani_Axelsson_Void_Fraction
     (X : Real; Ph : Properties.Phases; Sigma, Mass_Flux, G : Real)
      return Result;
   --  Drift flux with c0 = 1.19 and vgj = 0. Errors: x in [0,1].
   function Gregory_Scott_Void_Fraction
     (X : Real; Ph : Properties.Phases) return Result;
   --  Drift flux with c0 = 1.2, vgj = 0.35*sqrt(g*D). D in m.
   --  Errors: x in [0,1], mass_flux, diameter, g (> 0).
   function Nicklin_Wilkes_Davidson_Void_Fraction
     (X : Real; Ph : Properties.Phases; Mass_Flux, Diameter, G : Real)
      return Result;
   --  Drift flux with the Dix c0 (beta and ratio^0.1) and vgj = 2.9*scale.
   --  Errors: x in [0,1], sigma, mass_flux, g (> 0).
   function Dix_Void_Fraction
     (X : Real; Ph : Properties.Phases; Sigma, Mass_Flux, G : Real)
      return Result;
   --  Drift flux with c0 = 1+0.2*(1-x)*(g*D)^0.25*sqrt(rho_liquid/G).
   --  Errors: x in [0,1], sigma, mass_flux, diameter, g (> 0).
   function Rouhani_Axelsson_2_Void_Fraction
     (X : Real; Ph : Properties.Phases; Sigma, Mass_Flux, Diameter, G : Real)
      return Result;
end Ricemath_Fluid_Twophase.Void_Drift;
