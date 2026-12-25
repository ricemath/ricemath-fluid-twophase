with Ricemath_Fluid_Twophase.Checks;
with Ricemath_Fluid_Twophase.Measured;
--  SPARK_Mode is Off: correlations use IEEE floating-point arithmetic.

generic
   type Real is digits <>;
   with package Properties is new Ricemath_Fluid_Twophase.Phases (Real);
package Ricemath_Fluid_Twophase.Basic with SPARK_Mode => Off is
   package Validation is new Checks (Real);
   subtype Result is Validation.Result;
   --  Supply phases from Properties.New_Phases to all functions.
   --  alpha = x*rho_liquid / (x*rho_liquid + slip*(1-x)*rho_gas).
   --  No unit. Invalid_Input: nonfinite x or x outside [0,1], then nonpositive/nonfinite slip.
   function Slip_Void_Fraction
     (X : Real; Ph : Properties.Phases; Slip : Real) return Result;
   --  alpha = x*rho_liquid / (x*rho_liquid + (1-x)*rho_gas).
   --  No unit. Invalid_Input: nonfinite x or x outside [0,1].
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
   --  No unit. Invalid_Input: nonfinite x or x outside [0,1].
   --  No_Value: result nonfinite, including x = 0 and overflow.
   function Lockhart_Martinelli_Xtt
     (X : Real; Ph : Properties.Phases) return Result;

   --  Measured overloads: inputs with a standard deviation, in the order of
   --  the plain call. The correlation of the inputs is identity unless given
   --  (row-major: x, rho_liquid, rho_gas, mu_liquid, mu_gas, then slip for
   --  Slip_Void_Fraction). The C _propagate export does the work. The result
   --  is the measured output with its gradient and note, or the error of the
   --  plain call. The plain functions above do not change.
   package M renames Ricemath_Fluid_Twophase.Measured;
   subtype Measured_Phases is M.Measured_Phases;

   function Slip_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases; Slip : M.Measured)
      return M.Outcome;
   function Slip_Void_Fraction
     (X           : M.Measured;
      Ph          : Measured_Phases;
      Slip        : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome;
   function Homogeneous_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases) return M.Outcome;
   function Homogeneous_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases; Correlation : M.Correlation_Matrix)
      return M.Outcome;
   function Homogeneous_Density
     (X : M.Measured; Ph : Measured_Phases) return M.Outcome;
   function Homogeneous_Density
     (X : M.Measured; Ph : Measured_Phases; Correlation : M.Correlation_Matrix)
      return M.Outcome;
   function Mcadams_Viscosity
     (X : M.Measured; Ph : Measured_Phases) return M.Outcome;
   function Mcadams_Viscosity
     (X : M.Measured; Ph : Measured_Phases; Correlation : M.Correlation_Matrix)
      return M.Outcome;
   function Lockhart_Martinelli_Xtt
     (X : M.Measured; Ph : Measured_Phases) return M.Outcome;
   function Lockhart_Martinelli_Xtt
     (X : M.Measured; Ph : Measured_Phases; Correlation : M.Correlation_Matrix)
      return M.Outcome;

   --  Names of the inputs, for Image and Note_Text (slip is the sixth).
   Input_Names : constant M.Name_List;

private
   Name_X      : aliased constant String := "x";
   Name_RL     : aliased constant String := "rho_liquid";
   Name_RG     : aliased constant String := "rho_gas";
   Name_ML     : aliased constant String := "mu_liquid";
   Name_MG     : aliased constant String := "mu_gas";
   Name_Slip   : aliased constant String := "slip";
   Input_Names : constant M.Name_List :=
     [Name_X'Unchecked_Access,
      Name_RL'Unchecked_Access,
      Name_RG'Unchecked_Access,
      Name_ML'Unchecked_Access,
      Name_MG'Unchecked_Access,
      Name_Slip'Unchecked_Access];
end Ricemath_Fluid_Twophase.Basic;
