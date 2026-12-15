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

   function Drift_Flux_Quality
     (Alpha                         : Real;
      Ph                            : Properties.Phases;
      Mass_Flux, C0, Drift_Velocity : Real) return Result
   is
      Check                   : Result := Validation.Fraction ("alpha", Alpha);
      Q, P, D, Denominator, X : Real;
   begin
      Check :=
        (if Check.Success
         then Validation.Positive_Value ("mass_flux", Mass_Flux)
         else Check);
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

   function Total_Superficial_Velocity
     (X : Real; Ph : Properties.Phases; Mass_Flux : Real) return Result
   is
      Check : constant Result := Velocity_Checks (X, Mass_Flux);
   begin
      return
        (if not Check.Success
         then Check
         else
           Validation.Finite_Value
             (Mass_Flux
              * X
              / Ph.Rho_Gas
              + Mass_Flux * (1.0 - X) / Ph.Rho_Liquid));
   end Total_Superficial_Velocity;

   function Superficial_Gas_Velocity
     (X : Real; Ph : Properties.Phases; Mass_Flux : Real) return Result
   is
      Check : constant Result := Velocity_Checks (X, Mass_Flux);
   begin
      return
        (if not Check.Success
         then Check
         else Validation.Finite_Value (Mass_Flux * X / Ph.Rho_Gas));
   end Superficial_Gas_Velocity;

   function Superficial_Liquid_Velocity
     (X : Real; Ph : Properties.Phases; Mass_Flux : Real) return Result
   is
      Check : constant Result := Velocity_Checks (X, Mass_Flux);
   begin
      return
        (if not Check.Success
         then Check
         else Validation.Finite_Value (Mass_Flux * (1.0 - X) / Ph.Rho_Liquid));
   end Superficial_Liquid_Velocity;

   function Equilibrium_Quality
     (Enthalpy, H_Liquid, H_Gas : Real) return Result
   is
      Check : Result := Validation.Finite_Input ("enthalpy", Enthalpy);
   begin
      if Check.Success then
         Check := Validation.Finite_Input ("h_liquid", H_Liquid);
      end if;
      if Check.Success then
         Check := Validation.Finite_Input ("h_gas", H_Gas);
      end if;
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
      if Check.Success then
         Check := Validation.Positive_Value ("slip", Slip);
      end if;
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
