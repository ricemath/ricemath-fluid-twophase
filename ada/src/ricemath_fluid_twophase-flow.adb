with Ricemath_Fluid_Twophase.Float_Helpers;
--  SPARK_Mode is Off: flow functions use IEEE floating-point arithmetic.

package body Ricemath_Fluid_Twophase.Flow
  with SPARK_Mode => Off
is
   pragma Suppress (Validity_Check);
   pragma Suppress (Division_Check);
   package H is new Float_Helpers (Real);
   Drift_Reason : constant String :=
     "no quality gives this drift-flux void fraction";
   --  Rust builds the bound from an f64; Float cannot hold f64::MAX.
   C0_High      : constant Real :=
     (if Real'Digits < Long_Float'Digits
      then H.Infinity
      else Real (Long_Float'Last));

   --  Keep the first failure; else apply the check in `Next`.
   function Then_Fin (C : Result; Name : String; V : Real) return Result
   is (if C.Success then Validation.Finite_Input (Name, V) else C);
   function Then_Pos (C : Result; Name : String; V : Real) return Result
   is (if C.Success then Validation.Positive_Value (Name, V) else C);

   function Drift_Flux_Quality
     (Alpha                         : Real;
      Ph                            : Properties.Phases;
      Mass_Flux, C0, Drift_Velocity : Real) return Result
   is
      Check                   : Result := Validation.Fraction ("alpha", Alpha);
      Q, P, D, Denominator, X : Real;
   begin
      Check := Then_Pos (Check, "mass_flux", Mass_Flux);
      Check :=
        (if Check.Success
         then Validation.Between ("c0", C0, 1.0, C0_High)
         else Check);
      Check :=
        (if Check.Success
         then Validation.Non_Negative ("drift_velocity", Drift_Velocity)
         else Check);
      if not Check.Success then
         return Check;
      end if;
      Q := Ph.Rho_Gas / Ph.Rho_Liquid;
      P := (Ph.Rho_Liquid - Ph.Rho_Gas) / Ph.Rho_Liquid;
      D := Ph.Rho_Gas * Drift_Velocity / Mass_Flux;
      Denominator := 1.0 - Alpha * C0 * P;
      if Denominator <= 0.0 then
         return (Success => False, Fault => No_Value_Error (Drift_Reason));
      end if;
      X := Alpha * (C0 * Q + D) / Denominator;
      if not H.Is_Finite (X) or else X > 1.0 then
         return (Success => False, Fault => No_Value_Error (Drift_Reason));
      end if;
      return Validation.Finite_Value (X);
   end Drift_Flux_Quality;

   --  The checks shared by the three velocity functions.
   function Velocity_Checks (X, Mass_Flux : Real) return Result is
      Check : constant Result := Validation.Fraction ("x", X);
   begin
      return
        (if Check.Success
         then Validation.Non_Negative ("mass_flux", Mass_Flux)
         else Check);
   end Velocity_Checks;

   --  The check result, or the finite value V.
   function Fin_If (C : Result; V : Real) return Result
   is (if C.Success then Validation.Finite_Value (V) else C);

   function Total_Superficial_Velocity
     (X : Real; Ph : Properties.Phases; Mass_Flux : Real) return Result
   is (Fin_If (Velocity_Checks (X, Mass_Flux),
               Mass_Flux * X / Ph.Rho_Gas
               + Mass_Flux * (1.0 - X) / Ph.Rho_Liquid));

   function Superficial_Gas_Velocity
     (X : Real; Ph : Properties.Phases; Mass_Flux : Real) return Result
   is (Fin_If (Velocity_Checks (X, Mass_Flux), Mass_Flux * X / Ph.Rho_Gas));

   function Superficial_Liquid_Velocity
     (X : Real; Ph : Properties.Phases; Mass_Flux : Real) return Result
   is (Fin_If (Velocity_Checks (X, Mass_Flux),
               Mass_Flux * (1.0 - X) / Ph.Rho_Liquid));

   function Equilibrium_Quality
     (Enthalpy, H_Liquid, H_Gas : Real) return Result
   is
      Check : Result := Validation.Finite_Input ("enthalpy", Enthalpy);
   begin
      Check := Then_Fin (Check, "h_liquid", H_Liquid);
      Check := Then_Fin (Check, "h_gas", H_Gas);
      if not Check.Success then
         return Check;
      end if;
      if H_Gas <= H_Liquid then
         return
           (Success => False,
            Fault   =>
              Invalid_Input_Error ("h_gas", "must be greater than h_liquid"));
      end if;
      return
        Validation.Finite_Value ((Enthalpy - H_Liquid) / (H_Gas - H_Liquid));
   end Equilibrium_Quality;

   function Slip_Quality
     (Alpha : Real; Ph : Properties.Phases; Slip : Real) return Result
   is
      Check : Result := Validation.Fraction ("alpha", Alpha);
      A     : Real;
   begin
      Check := Then_Pos (Check, "slip", Slip);
      if not Check.Success then
         return Check;
      end if;
      A := Alpha * Slip * Ph.Rho_Gas;
      return Validation.Finite_Value (A / (A + (1.0 - Alpha) * Ph.Rho_Liquid));
   end Slip_Quality;

   function Slip_Ratio (X, Alpha : Real; Ph : Properties.Phases) return Result
   is
      Check : Result := Validation.Open_Fraction ("x", X);
   begin
      if Check.Success then
         Check := Validation.Open_Fraction ("alpha", Alpha);
      end if;
      if not Check.Success then
         return Check;
      end if;
      return
        Validation.Finite_Value
          ((X * (1.0 - Alpha))
           / ((1.0 - X) * Alpha)
           * (Ph.Rho_Liquid / Ph.Rho_Gas));
   end Slip_Ratio;
end Ricemath_Fluid_Twophase.Flow;
