with Ricemath_Fluid_Twophase.Float_Helpers;
--  SPARK_Mode is Off: correlations use IEEE floating-point arithmetic.

package body Ricemath_Fluid_Twophase.Chisholm
  with SPARK_Mode => Off
is
   pragma Suppress (Validity_Check);
   pragma Suppress (Division_Check);
   package H is new Float_Helpers (Real);
   function Nonnegative (Name : String; X : Real) return Result
   is (if not H.Is_Finite (X)
       then
         (Success => False,
          Fault   => Invalid_Input_Error (Name, "must be finite"))
       elsif X < 0.0
       then
         (Success => False,
          Fault   => Invalid_Input_Error (Name, "must be at least 0"))
       else (Success => True, Value => X));

   function Martinelli_Parameter (Dp_Liquid, Dp_Gas : Real) return Result is
      Check : Result := Nonnegative ("dp_liquid", Dp_Liquid);
   begin
      if not Check.Success then
         return Check;
      end if;
      Check := Validation.Positive_Value ("dp_gas", Dp_Gas);
      if not Check.Success then
         return Check;
      end if;
      return (Success => True, Value => H.Sqrt (Dp_Liquid) / H.Sqrt (Dp_Gas));
   end Martinelli_Parameter;

   function Chisholm_Liquid_Multiplier (Martinelli, C : Real) return Result is
      Check : Result := Validation.Positive_Value ("martinelli", Martinelli);
      R     : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      Check := Nonnegative ("c", C);
      if not Check.Success then
         return Check;
      end if;
      R := 1.0 / Martinelli;
      return Validation.Finite_Value (1.0 + R * (C + R));
   end Chisholm_Liquid_Multiplier;

   function Chisholm_Gas_Multiplier (Martinelli, C : Real) return Result is
      Check : Result := Nonnegative ("martinelli", Martinelli);
   begin
      if not Check.Success then
         return Check;
      end if;
      Check := Nonnegative ("c", C);
      if not Check.Success then
         return Check;
      end if;
      return Validation.Finite_Value (1.0 + Martinelli * (C + Martinelli));
   end Chisholm_Gas_Multiplier;

   function Lockhart_Martinelli_Gradient
     (Dp_Liquid, Dp_Gas, C : Real) return Result
   is
      Check : Result := Nonnegative ("dp_liquid", Dp_Liquid);
   begin
      if not Check.Success then
         return Check;
      end if;
      Check := Nonnegative ("dp_gas", Dp_Gas);
      if not Check.Success then
         return Check;
      end if;
      Check := Nonnegative ("c", C);
      if not Check.Success then
         return Check;
      end if;
      return
        Validation.Finite_Value
          (Dp_Liquid + C * H.Sqrt (Dp_Liquid) * H.Sqrt (Dp_Gas) + Dp_Gas);
   end Lockhart_Martinelli_Gradient;

   function Chisholm_B_Coefficient (Gamma, Mass_Flux : Real) return Result is
      Check : Result := Validation.Positive_Value ("gamma", Gamma);
      Low_B : constant Long_Float := 4.8;
      B     : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      Check := Validation.Positive_Value ("mass_flux", Mass_Flux);
      if not Check.Success then
         return Check;
      end if;
      if Gamma <= 9.5 then
         B :=
           (if Mass_Flux <= 500.0
            then Real (Low_B)
            elsif Mass_Flux < 1900.0
            then 2400.0 / Mass_Flux
            else 55.0 / H.Sqrt (Mass_Flux));
      elsif Gamma <= 28.0 then
         B :=
           (if Mass_Flux <= 600.0
            then 520.0 / Gamma / H.Sqrt (Mass_Flux)
            else 21.0 / Gamma);
      else
         B := 15000.0 / Gamma / Gamma / H.Sqrt (Mass_Flux);
      end if;
      return Validation.Finite_Value (B);
   end Chisholm_B_Coefficient;

   function Chisholm_B_Multiplier
     (X, Dp_Liquid_Only, Dp_Gas_Only, Mass_Flux : Real) return Result
   is
      Check : Result := Validation.Fraction ("x", X);
      Gamma : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      Check := Validation.Positive_Value ("dp_liquid_only", Dp_Liquid_Only);
      if not Check.Success then
         return Check;
      end if;
      Check := Validation.Positive_Value ("dp_gas_only", Dp_Gas_Only);
      if not Check.Success then
         return Check;
      end if;
      Check := Validation.Positive_Value ("mass_flux", Mass_Flux);
      if not Check.Success then
         return Check;
      end if;
      if X = 0.0 or else Dp_Liquid_Only = Dp_Gas_Only then
         return (Success => True, Value => 1.0);
      end if;
      Gamma := H.Sqrt (Dp_Gas_Only) / H.Sqrt (Dp_Liquid_Only);
      Check := Validation.Finite_Value (Gamma);
      if not Check.Success then
         return Check;
      end if;
      Check := Chisholm_B_Coefficient (Gamma, Mass_Flux);
      if not Check.Success then
         return Check;
      end if;
      return
        Validation.Finite_Value
          (1.0
           + (Gamma * Gamma - 1.0)
             * (Check.Value
                * H.Powf (X * (1.0 - X), 0.875)
                + H.Powf (X, 1.75)));
   end Chisholm_B_Multiplier;

   function Chisholm_B_Gradient
     (X, Dp_Liquid_Only, Dp_Gas_Only, Mass_Flux : Real) return Result
   is
      M : constant Result :=
        Chisholm_B_Multiplier (X, Dp_Liquid_Only, Dp_Gas_Only, Mass_Flux);
   begin
      if not M.Success then
         return M;
      end if;
      return Validation.Finite_Value (M.Value * Dp_Liquid_Only);
   end Chisholm_B_Gradient;
end Ricemath_Fluid_Twophase.Chisholm;
