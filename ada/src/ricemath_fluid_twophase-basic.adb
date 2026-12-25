with Ricemath_Fluid_Twophase.Float_Helpers;
--  SPARK_Mode is Off: correlations use IEEE floating-point arithmetic.

package body Ricemath_Fluid_Twophase.Basic
  with SPARK_Mode => Off
is
   pragma Suppress (Validity_Check);
   pragma Suppress (Division_Check);
   package H is new Float_Helpers (Real);

   function Slip_Void_Fraction
     (X : Real; Ph : Properties.Phases; Slip : Real) return Result
   is
      Check : Validation.Result := Validation.Fraction ("x", X);
      A     : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      Check := Validation.Positive_Value ("slip", Slip);
      if not Check.Success then
         return Check;
      end if;
      A := X * Ph.Rho_Liquid;
      return
        (Success => True, Value => A / (A + Slip * (1.0 - X) * Ph.Rho_Gas));
   end Slip_Void_Fraction;

   function Homogeneous_Void_Fraction
     (X : Real; Ph : Properties.Phases) return Result
   is
      Check : constant Validation.Result := Validation.Fraction ("x", X);
      A     : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      A := X * Ph.Rho_Liquid;
      return (Success => True, Value => A / (A + (1.0 - X) * Ph.Rho_Gas));
   end Homogeneous_Void_Fraction;

   --  Both mixture properties use the same harmonic mean and quality check.
   function Mixture (X, Gas, Liquid : Real) return Result is
      Check : constant Validation.Result := Validation.Fraction ("x", X);
   begin
      if not Check.Success then
         return Check;
      end if;
      return
        (Success => True, Value => Gas / (X + (1.0 - X) * (Gas / Liquid)));
   end Mixture;

   function Homogeneous_Density
     (X : Real; Ph : Properties.Phases) return Result
   is (Mixture (X, Ph.Rho_Gas, Ph.Rho_Liquid));

   function Mcadams_Viscosity (X : Real; Ph : Properties.Phases) return Result
   is (Mixture (X, Ph.Mu_Gas, Ph.Mu_Liquid));

   function Lockhart_Martinelli_Xtt
     (X : Real; Ph : Properties.Phases) return Result
   is
      Check           : constant Result := Validation.Fraction ("x", X);
      Power_Quality   : constant Long_Float := 0.9;
      Power_Viscosity : constant Long_Float := 0.1;
      Q, D, V         : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      Q := H.Powf ((1.0 - X) / X, Real (Power_Quality));
      D := H.Sqrt (Ph.Rho_Gas / Ph.Rho_Liquid);
      V := H.Powf (Ph.Mu_Liquid / Ph.Mu_Gas, Real (Power_Viscosity));
      return Validation.Finite_Value (Q * D * V);
   end Lockhart_Martinelli_Xtt;

   --  Measured overloads: the C exports of the capi crate, through Measured.
   function Slip_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases; Slip : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Slip_Void_Fraction,
          [X, Ph.Rho_Liquid, Ph.Rho_Gas, Ph.Mu_Liquid, Ph.Mu_Gas, Slip],
          M.No_Correlation,
          Input_Names (1 .. 6)));
   function Slip_Void_Fraction
     (X           : M.Measured;
      Ph          : Measured_Phases;
      Slip        : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Slip_Void_Fraction,
          [X, Ph.Rho_Liquid, Ph.Rho_Gas, Ph.Mu_Liquid, Ph.Mu_Gas, Slip],
          Correlation,
          Input_Names (1 .. 6)));
   function Homogeneous_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases) return M.Outcome
   is (M.Propagate
         (M.Homogeneous_Void_Fraction,
          [X, Ph.Rho_Liquid, Ph.Rho_Gas, Ph.Mu_Liquid, Ph.Mu_Gas],
          M.No_Correlation,
          Input_Names (1 .. 5)));
   function Homogeneous_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases; Correlation : M.Correlation_Matrix)
      return M.Outcome
   is (M.Propagate
         (M.Homogeneous_Void_Fraction,
          [X, Ph.Rho_Liquid, Ph.Rho_Gas, Ph.Mu_Liquid, Ph.Mu_Gas],
          Correlation,
          Input_Names (1 .. 5)));
   function Homogeneous_Density
     (X : M.Measured; Ph : Measured_Phases) return M.Outcome
   is (M.Propagate
         (M.Homogeneous_Density,
          [X, Ph.Rho_Liquid, Ph.Rho_Gas, Ph.Mu_Liquid, Ph.Mu_Gas],
          M.No_Correlation,
          Input_Names (1 .. 5)));
   function Homogeneous_Density
     (X : M.Measured; Ph : Measured_Phases; Correlation : M.Correlation_Matrix)
      return M.Outcome
   is (M.Propagate
         (M.Homogeneous_Density,
          [X, Ph.Rho_Liquid, Ph.Rho_Gas, Ph.Mu_Liquid, Ph.Mu_Gas],
          Correlation,
          Input_Names (1 .. 5)));
   function Mcadams_Viscosity
     (X : M.Measured; Ph : Measured_Phases) return M.Outcome
   is (M.Propagate
         (M.Mcadams_Viscosity,
          [X, Ph.Rho_Liquid, Ph.Rho_Gas, Ph.Mu_Liquid, Ph.Mu_Gas],
          M.No_Correlation,
          Input_Names (1 .. 5)));
   function Mcadams_Viscosity
     (X : M.Measured; Ph : Measured_Phases; Correlation : M.Correlation_Matrix)
      return M.Outcome
   is (M.Propagate
         (M.Mcadams_Viscosity,
          [X, Ph.Rho_Liquid, Ph.Rho_Gas, Ph.Mu_Liquid, Ph.Mu_Gas],
          Correlation,
          Input_Names (1 .. 5)));
   function Lockhart_Martinelli_Xtt
     (X : M.Measured; Ph : Measured_Phases) return M.Outcome
   is (M.Propagate
         (M.Lockhart_Martinelli_Xtt,
          [X, Ph.Rho_Liquid, Ph.Rho_Gas, Ph.Mu_Liquid, Ph.Mu_Gas],
          M.No_Correlation,
          Input_Names (1 .. 5)));
   function Lockhart_Martinelli_Xtt
     (X : M.Measured; Ph : Measured_Phases; Correlation : M.Correlation_Matrix)
      return M.Outcome
   is (M.Propagate
         (M.Lockhart_Martinelli_Xtt,
          [X, Ph.Rho_Liquid, Ph.Rho_Gas, Ph.Mu_Liquid, Ph.Mu_Gas],
          Correlation,
          Input_Names (1 .. 5)));
end Ricemath_Fluid_Twophase.Basic;
