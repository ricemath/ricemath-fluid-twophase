with Ricemath_Fluid_Twophase.Float_Helpers;
--  SPARK_Mode is Off: correlations use IEEE floating-point arithmetic.

package body Ricemath_Fluid_Twophase.Critical_Fittings
  with SPARK_Mode => Off
is
   pragma Suppress (Validity_Check);
   pragma Suppress (Division_Check);
   package H is new Float_Helpers (Real);
   function Next (C, N : Result) return Result
   is (if C.Success then N else C);

   function Densities (Rho_Liquid, Rho_Gas : Real) return Result is
      Check : constant Result :=
        Next
          (Validation.Positive_Value ("rho_liquid", Rho_Liquid),
           Validation.Positive_Value ("rho_gas", Rho_Gas));
   begin
      if not Check.Success then
         return Check;
      end if;
      if Rho_Liquid < Rho_Gas then
         return
           (Success => False,
            Fault   =>
              Invalid_Input_Error ("rho_gas", "must not exceed rho_liquid"));
      end if;
      return Check;
   end Densities;

   function Critical_Pressure_Ratio_Leung (W : Real) return Result is
      Check                           : constant Result :=
        Validation.Positive_Value ("w", W);
      W2, A, Lo, Hi, Mid, S, Residual : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      W2 := W * W;
      A := W2 - 2.0 * W;
      Lo := 0.0;
      Hi := 1.0;
      for I in 1 .. 200 loop
         Mid := 0.5 * (Lo + Hi);
         exit when Mid <= Lo or else Mid >= Hi;
         S := 1.0 - Mid;
         Residual :=
           Mid * Mid + A * S * S + 2.0 * W2 * H.Ln (Mid) + 2.0 * W2 * S;
         if Residual < 0.0 then
            Lo := Mid;
         else
            Hi := Mid;
         end if;
      end loop;
      return Validation.Finite_Value (0.5 * (Lo + Hi));
   end Critical_Pressure_Ratio_Leung;

   function Critical_Mass_Flux_Leung (W, P0, Rho0 : Real) return Result is
      Check : Result :=
        Next
          (Next
             (Validation.Positive_Value ("w", W),
              Validation.Positive_Value ("p0", P0)),
           Validation.Positive_Value ("rho0", Rho0));
   begin
      if not Check.Success then
         return Check;
      end if;
      Check := Critical_Pressure_Ratio_Leung (W);
      if not Check.Success then
         return Check;
      end if;
      return Validation.Finite_Value (Check.Value * H.Sqrt (P0 * Rho0 / W));
   end Critical_Mass_Flux_Leung;

   function Critical_Slip_Ratio_Fauske
     (Rho_Liquid, Rho_Gas : Real) return Result
   is
      Check : constant Result := Densities (Rho_Liquid, Rho_Gas);
   begin
      if not Check.Success then
         return Check;
      end if;
      return Validation.Finite_Value (H.Sqrt (Rho_Liquid / Rho_Gas));
   end Critical_Slip_Ratio_Fauske;

   function Critical_Slip_Ratio_Moody
     (Rho_Liquid, Rho_Gas : Real) return Result
   is
      Check : constant Result := Densities (Rho_Liquid, Rho_Gas);
   begin
      if not Check.Success then
         return Check;
      end if;
      return
        Validation.Finite_Value
          (H.Powf (Rho_Liquid / Rho_Gas, 1.0 / Real'(3.0)));
   end Critical_Slip_Ratio_Moody;

   function Fitting_Multiplier_Homogeneous
     (X, Rho_Liquid, Rho_Gas : Real) return Result
   is
      Check : constant Result :=
        Next (Validation.Fraction ("x", X), Densities (Rho_Liquid, Rho_Gas));
   begin
      if not Check.Success then
         return Check;
      end if;
      return Validation.Finite_Value (1.0 + X * (Rho_Liquid / Rho_Gas - 1.0));
   end Fitting_Multiplier_Homogeneous;

   function Fitting_Multiplier_Chisholm
     (X, Rho_Liquid, Rho_Gas, B : Real) return Result
   is
      Check : constant Result :=
        Next
          (Next
             (Validation.Fraction ("x", X), Densities (Rho_Liquid, Rho_Gas)),
           Validation.Between ("b", B, 0.0, Real'Last));
   begin
      if not Check.Success then
         return Check;
      end if;
      return
        Validation.Finite_Value
          (1.0 + (Rho_Liquid / Rho_Gas - 1.0) * (B * X * (1.0 - X) + X * X));
   end Fitting_Multiplier_Chisholm;
end Ricemath_Fluid_Twophase.Critical_Fittings;
