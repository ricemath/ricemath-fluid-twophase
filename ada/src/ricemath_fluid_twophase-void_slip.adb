with Ricemath_Fluid_Twophase.Float_Helpers;
with System;
--  SPARK_Mode is Off: IEEE floating-point arithmetic.

package body Ricemath_Fluid_Twophase.Void_Slip
  with SPARK_Mode => Off
is
   pragma Suppress (Validity_Check);
   pragma Suppress (Division_Check);
   package H is new Float_Helpers (Real);
   function Next (C, N : Result) return Result
   is (if C.Success then N else C);
   function Const (C : Long_Float) return Real
   is (Real (C));
   Smith_K : constant Real := Const (0.4);
   --  Check x, then the slip as a finite value, then the slip void fraction.
   function With_Slip
     (X : Real; Ph : Properties.Phases; Slip : Real) return Result
   is (Next
         (Next (Validation.Fraction ("x", X), Validation.Finite_Value (Slip)),
          B.Slip_Void_Fraction (X, Ph, Slip)));
   function Zivi_Void_Fraction (X : Real; Ph : Properties.Phases) return Result
   is (With_Slip (X, Ph, H.Cbrt (Ph.Rho_Liquid / Ph.Rho_Gas)));
   function Chisholm_Void_Fraction
     (X : Real; Ph : Properties.Phases) return Result
   is (With_Slip
         (X, Ph, H.Sqrt (1.0 + X * (Ph.Rho_Liquid / Ph.Rho_Gas - 1.0))));
   function Smith_Slip (X : Real; Ph : Properties.Phases) return Real is
      R : constant Real := Ph.Rho_Liquid / Ph.Rho_Gas;
      Q : constant Real := Smith_K * (1.0 - X);
   begin
      return Smith_K + (1.0 - Smith_K) * H.Sqrt ((X * R + Q) / (X + Q));
   end Smith_Slip;
   function Smith_Void_Fraction
     (X : Real; Ph : Properties.Phases) return Result
   is (With_Slip (X, Ph, Smith_Slip (X, Ph)));
   function Armand_Void_Fraction
     (X : Real; Ph : Properties.Phases) return Result
   is
      A : constant Result := B.Homogeneous_Void_Fraction (X, Ph);
   begin
      if not Validation.Fraction ("x", X).Success then
         return Validation.Fraction ("x", X);
      elsif not A.Success then
         return A;
      end if;
      return (Success => True, Value => Const (0.833) * A.Value);
   end Armand_Void_Fraction;
   function Lockhart_Martinelli_Void_Fraction
     (X : Real; Ph : Properties.Phases) return Result
   is
      T : constant Real :=
        H.Powf ((1.0 - X) / X, Const (0.9))
        * H.Sqrt (Ph.Rho_Gas / Ph.Rho_Liquid)
        * H.Powf (Ph.Mu_Liquid / Ph.Mu_Gas, Const (0.1));
   begin
      return
        Next
          (Validation.Fraction ("x", X),
           (Success => True,
            Value   => 1.0 / (1.0 + Const (0.28) * H.Powf (T, Const (0.71)))));
   end Lockhart_Martinelli_Void_Fraction;
   function Fauske_Void_Fraction
     (X : Real; Ph : Properties.Phases) return Result
   is (With_Slip (X, Ph, H.Sqrt (Ph.Rho_Liquid / Ph.Rho_Gas)));
   function Huq_Loth_Void_Fraction
     (X : Real; Ph : Properties.Phases) return Result
   is
      R    : constant Real := Ph.Rho_Liquid / Ph.Rho_Gas;
      Two  : constant Real := 2.0;
      S    : constant Real :=
        H.Sqrt (1.0 + Const (4.0) * X * (1.0 - X) * (R - 1.0));
      Lift : constant Real :=
        Const (4.0) * (1.0 - X) * (R - 1.0) / (S + 1.0) + Two;
   begin
      return
        Next
          (Validation.Fraction ("x", X),
           Validation.Finite_Value
             ((Two * R - 1.0 + S) * X * Lift / (Two * R * (S + 1.0))));
   end Huq_Loth_Void_Fraction;
   function Baroczy_Void_Fraction
     (X : Real; Ph : Properties.Phases) return Result
   is
      T : constant Real :=
        H.Powf ((1.0 - X) / X, Const (0.74))
        * H.Powf (Ph.Rho_Gas / Ph.Rho_Liquid, Const (0.65))
        * H.Powf (Ph.Mu_Liquid / Ph.Mu_Gas, Const (0.13));
   begin
      return
        Next
          (Validation.Fraction ("x", X),
           Validation.Finite_Value (1.0 / (1.0 + T)));
   end Baroczy_Void_Fraction;

   --  Measured overloads: the C exports of the capi crate.
   subtype C_Fn is M.C_Propagate;

   function Zivi_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return M.C_Int
   with Import, Convention => C,
        External_Name => "rm_fluidtwophase_zivi_void_fraction_propagate";
   function Chisholm_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return M.C_Int
   with Import, Convention => C,
        External_Name =>
          "rm_fluidtwophase_chisholm_void_fraction_propagate";
   function Smith_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return M.C_Int
   with Import, Convention => C,
        External_Name => "rm_fluidtwophase_smith_void_fraction_propagate";
   function Armand_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return M.C_Int
   with Import, Convention => C,
        External_Name => "rm_fluidtwophase_armand_void_fraction_propagate";
   function Lockhart_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return M.C_Int
   with Import, Convention => C,
        External_Name =>
          "rm_fluidtwophase_lockhart_martinelli_void_fraction_propagate";
   function Fauske_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return M.C_Int
   with Import, Convention => C,
        External_Name => "rm_fluidtwophase_fauske_void_fraction_propagate";
   function Huq_Loth_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return M.C_Int
   with Import, Convention => C,
        External_Name =>
          "rm_fluidtwophase_huq_loth_void_fraction_propagate";
   function Baroczy_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return M.C_Int
   with Import, Convention => C,
        External_Name => "rm_fluidtwophase_baroczy_void_fraction_propagate";

   --  Inputs in the order of the plain call, then the C export.
   function Run
     (Fn          : C_Fn;
      X           : M.Measured;
      Ph          : Measured_Phases;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (Fn,
          [X, Ph.Rho_Liquid, Ph.Rho_Gas, Ph.Mu_Liquid, Ph.Mu_Gas],
          Correlation,
          Input_Names));

   function Zivi_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases) return M.Outcome
   is (Run (Zivi_C'Access, X, Ph, M.No_Correlation));
   function Zivi_Void_Fraction
     (X  : M.Measured; Ph : Measured_Phases;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (Run (Zivi_C'Access, X, Ph, Correlation));
   function Chisholm_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases) return M.Outcome
   is (Run (Chisholm_C'Access, X, Ph, M.No_Correlation));
   function Chisholm_Void_Fraction
     (X  : M.Measured; Ph : Measured_Phases;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (Run (Chisholm_C'Access, X, Ph, Correlation));
   function Smith_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases) return M.Outcome
   is (Run (Smith_C'Access, X, Ph, M.No_Correlation));
   function Smith_Void_Fraction
     (X  : M.Measured; Ph : Measured_Phases;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (Run (Smith_C'Access, X, Ph, Correlation));
   function Armand_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases) return M.Outcome
   is (Run (Armand_C'Access, X, Ph, M.No_Correlation));
   function Armand_Void_Fraction
     (X  : M.Measured; Ph : Measured_Phases;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (Run (Armand_C'Access, X, Ph, Correlation));
   function Lockhart_Martinelli_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases) return M.Outcome
   is (Run (Lockhart_C'Access, X, Ph, M.No_Correlation));
   function Lockhart_Martinelli_Void_Fraction
     (X  : M.Measured; Ph : Measured_Phases;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (Run (Lockhart_C'Access, X, Ph, Correlation));
   function Fauske_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases) return M.Outcome
   is (Run (Fauske_C'Access, X, Ph, M.No_Correlation));
   function Fauske_Void_Fraction
     (X  : M.Measured; Ph : Measured_Phases;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (Run (Fauske_C'Access, X, Ph, Correlation));
   function Huq_Loth_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases) return M.Outcome
   is (Run (Huq_Loth_C'Access, X, Ph, M.No_Correlation));
   function Huq_Loth_Void_Fraction
     (X  : M.Measured; Ph : Measured_Phases;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (Run (Huq_Loth_C'Access, X, Ph, Correlation));
   function Baroczy_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases) return M.Outcome
   is (Run (Baroczy_C'Access, X, Ph, M.No_Correlation));
   function Baroczy_Void_Fraction
     (X  : M.Measured; Ph : Measured_Phases;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (Run (Baroczy_C'Access, X, Ph, Correlation));
end Ricemath_Fluid_Twophase.Void_Slip;
