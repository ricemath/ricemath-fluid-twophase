with Ricemath_Fluid_Twophase.Basic;
with Ricemath_Fluid_Twophase.Checks;
--  SPARK_Mode is Off: slip correlations use IEEE floating-point arithmetic.

generic
   type Real is digits <>;
   with package Properties is new Ricemath_Fluid_Twophase.Phases (Real);
package Ricemath_Fluid_Twophase.Void_Slip with SPARK_Mode => Off is
   package B is new Ricemath_Fluid_Twophase.Basic (Real, Properties);
   package Validation renames B.Validation;
   subtype Result is Validation.Result;
   --  No correlation range is checked. All functions: no unit; errors:
   --  x in [0,1] (Invalid_Input), nonfinite slip or result (No_Value).
   --  Slip S = (rho_liquid/rho_gas)^(1/3), then the slip void fraction.
   function Zivi_Void_Fraction
     (X : Real; Ph : Properties.Phases) return Result;
   --  Slip S = sqrt(1+x*(rho_liquid/rho_gas-1)).
   function Chisholm_Void_Fraction
     (X : Real; Ph : Properties.Phases) return Result;
   --  Slip S = k+(1-k)*sqrt((x*r+q)/(x+q)), k = 0.4, q = k*(1-x), r = rho_l/rho_g.
   function Smith_Void_Fraction
     (X : Real; Ph : Properties.Phases) return Result;
   --  alpha = 0.833*homogeneous void fraction.
   function Armand_Void_Fraction
     (X : Real; Ph : Properties.Phases) return Result;
   --  alpha = 1/(1+0.28*T^0.71), T = ((1-x)/x)^0.9*sqrt(rho_g/rho_l)*(mu_l/mu_g)^0.1.
   --  No_Value is not raised: the result can be nonfinite.
   function Lockhart_Martinelli_Void_Fraction
     (X : Real; Ph : Properties.Phases) return Result;
   --  Slip S = sqrt(rho_liquid/rho_gas).
   function Fauske_Void_Fraction
     (X : Real; Ph : Properties.Phases) return Result;
   --  alpha = (2r-1+s)*x*lift/(2r*(s+1)), s = sqrt(1+4x(1-x)(r-1)),
   --  lift = 4(1-x)(r-1)/(s+1)+2.
   function Huq_Loth_Void_Fraction
     (X : Real; Ph : Properties.Phases) return Result;
   --  alpha = 1/(1+T), T = ((1-x)/x)^0.74*(rho_g/rho_l)^0.65*(mu_l/mu_g)^0.13.
   function Baroczy_Void_Fraction
     (X : Real; Ph : Properties.Phases) return Result;
end Ricemath_Fluid_Twophase.Void_Slip;
