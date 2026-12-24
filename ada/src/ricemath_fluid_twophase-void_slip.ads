with Ricemath_Fluid_Twophase.Basic;
with Ricemath_Fluid_Twophase.Measured;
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

   --  Measured overloads: inputs with a standard deviation, in the order of
   --  the plain call. The correlation of the inputs is identity unless given
   --  (5 x 5, row-major: x, rho_liquid, rho_gas, mu_liquid, mu_gas).
   --  The C _propagate export does the work. The result is the measured
   --  output with its gradient and note, or the error of the plain call.
   --  The plain functions above do not change.
   package M renames Ricemath_Fluid_Twophase.Measured;
   subtype Measured_Phases is M.Measured_Phases;

   function Zivi_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases) return M.Outcome;
   function Zivi_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases; Correlation : M.Correlation_Matrix)
      return M.Outcome;
   function Chisholm_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases) return M.Outcome;
   function Chisholm_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases; Correlation : M.Correlation_Matrix)
      return M.Outcome;
   function Smith_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases) return M.Outcome;
   function Smith_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases; Correlation : M.Correlation_Matrix)
      return M.Outcome;
   function Armand_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases) return M.Outcome;
   function Armand_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases; Correlation : M.Correlation_Matrix)
      return M.Outcome;
   function Lockhart_Martinelli_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases) return M.Outcome;
   function Lockhart_Martinelli_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases; Correlation : M.Correlation_Matrix)
      return M.Outcome;
   function Fauske_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases) return M.Outcome;
   function Fauske_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases; Correlation : M.Correlation_Matrix)
      return M.Outcome;
   function Huq_Loth_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases) return M.Outcome;
   function Huq_Loth_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases; Correlation : M.Correlation_Matrix)
      return M.Outcome;
   function Baroczy_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases) return M.Outcome;
   function Baroczy_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases; Correlation : M.Correlation_Matrix)
      return M.Outcome;

   --  Names of the five inputs, for Image and Note_Text.
   Input_Names : constant M.Name_List;

private
   Name_X      : aliased constant String := "x";
   Name_RL     : aliased constant String := "rho_liquid";
   Name_RG     : aliased constant String := "rho_gas";
   Name_ML     : aliased constant String := "mu_liquid";
   Name_MG     : aliased constant String := "mu_gas";
   Input_Names : constant M.Name_List :=
     [Name_X'Unchecked_Access,
      Name_RL'Unchecked_Access,
      Name_RG'Unchecked_Access,
      Name_ML'Unchecked_Access,
      Name_MG'Unchecked_Access];
end Ricemath_Fluid_Twophase.Void_Slip;
