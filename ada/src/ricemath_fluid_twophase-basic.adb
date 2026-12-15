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
      Check : Validation.Check_Result := Validation.Fraction ("x", X);
      A     : Real;
   begin
      if not Check.Success then
         return (Success => False, Fault => Check.Fault);
      end if;
      Check := Validation.Positive_Value ("slip", Slip);
      if not Check.Success then
         return (Success => False, Fault => Check.Fault);
      end if;
      A := X * Ph.Rho_Liquid;
      return
        (Success => True, Value => A / (A + Slip * (1.0 - X) * Ph.Rho_Gas));
   end Slip_Void_Fraction;

   function Homogeneous_Void_Fraction
     (X : Real; Ph : Properties.Phases) return Result
   is
      Check : constant Validation.Check_Result := Validation.Fraction ("x", X);
      A     : Real;
   begin
      if not Check.Success then
         return (Success => False, Fault => Check.Fault);
      end if;
      A := X * Ph.Rho_Liquid;
      return (Success => True, Value => A / (A + (1.0 - X) * Ph.Rho_Gas));
   end Homogeneous_Void_Fraction;

   function Homogeneous_Density
     (X : Real; Ph : Properties.Phases) return Result
   is
      Check   : constant Validation.Check_Result :=
        Validation.Fraction ("x", X);
      Rho_Gas : constant Real := Ph.Rho_Gas;
   begin
      if not Check.Success then
         return (Success => False, Fault => Check.Fault);
      end if;
      return
        (Success => True,
         Value   => Rho_Gas / (X + (1.0 - X) * (Rho_Gas / Ph.Rho_Liquid)));
   end Homogeneous_Density;

   function Mcadams_Viscosity (X : Real; Ph : Properties.Phases) return Result
   is
      Check  : constant Validation.Check_Result :=
        Validation.Fraction ("x", X);
      Mu_Gas : constant Real := Ph.Mu_Gas;
   begin
      if not Check.Success then
         return (Success => False, Fault => Check.Fault);
      end if;
      return
        (Success => True,
         Value   => Mu_Gas / (X + (1.0 - X) * (Mu_Gas / Ph.Mu_Liquid)));
   end Mcadams_Viscosity;

   function Lockhart_Martinelli_Xtt
     (X : Real; Ph : Properties.Phases) return Result
   is
      Check           : constant Validation.Check_Result :=
        Validation.Fraction ("x", X);
      Power_Quality   : constant Long_Float := 0.9;
      Power_Viscosity : constant Long_Float := 0.1;
      Q, D, V         : Real;
   begin
      if not Check.Success then
         return (Success => False, Fault => Check.Fault);
      end if;
      Q := H.Powf ((1.0 - X) / X, Real (Power_Quality));
      D := H.Sqrt (Ph.Rho_Gas / Ph.Rho_Liquid);
      V := H.Powf (Ph.Mu_Liquid / Ph.Mu_Gas, Real (Power_Viscosity));
      return Validation.Finite_Value (Q * D * V);
   end Lockhart_Martinelli_Xtt;
end Ricemath_Fluid_Twophase.Basic;
