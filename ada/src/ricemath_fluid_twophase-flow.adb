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
   function Then_Nn (C : Result; Name : String; V : Real) return Result
   is (if C.Success then Validation.Non_Negative (Name, V) else C);
   function Drift_Flux_Quality
     (Alpha                         : Real;
      Ph                            : Properties.Phases;
      Mass_Flux, C0, Drift_Velocity : Real) return Result
   is
      Check                   : Result := Validation.Fraction ("alpha", Alpha);
      Q, P, D, Denominator, X : Real;
   begin
      Check := Then_Pos (Check, "mass_flux", Mass_Flux);
      if Check.Success then
         Check := Validation.Between ("c0", C0, 1.0, C0_High);
      end if;
      if Check.Success then
         Check := Validation.Non_Negative ("drift_velocity", Drift_Velocity);
      end if;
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
   function Velocity_Checks (X, Mass_Flux : Real) return Result
   is (Then_Nn (Validation.Fraction ("x", X), "mass_flux", Mass_Flux));
   --  The check result, or the finite value V.
   function Fin_If (C : Result; V : Real) return Result
   is (if C.Success then Validation.Finite_Value (V) else C);
   function Total_Superficial_Velocity
     (X : Real; Ph : Properties.Phases; Mass_Flux : Real) return Result
   is (Fin_If
         (Velocity_Checks (X, Mass_Flux),
          Mass_Flux * X / Ph.Rho_Gas + Mass_Flux * (1.0 - X) / Ph.Rho_Liquid));
   function Superficial_Gas_Velocity
     (X : Real; Ph : Properties.Phases; Mass_Flux : Real) return Result
   is (Fin_If (Velocity_Checks (X, Mass_Flux), Mass_Flux * X / Ph.Rho_Gas));
   function Superficial_Liquid_Velocity
     (X : Real; Ph : Properties.Phases; Mass_Flux : Real) return Result
   is (Fin_If
         (Velocity_Checks (X, Mass_Flux),
          Mass_Flux * (1.0 - X) / Ph.Rho_Liquid));
   function Equilibrium_Quality
     (Enthalpy, H_Liquid, H_Gas : Real) return Result
   is
      Check : Result := Validation.Finite_Input ("enthalpy", Enthalpy);
   begin
      Check := Then_Fin (Check, "h_liquid", H_Liquid);
      Check := Then_Fin (Check, "h_gas", H_Gas);
      if Check.Success and then H_Gas <= H_Liquid then
         return
           (Success => False,
            Fault   =>
              Invalid_Input_Error ("h_gas", "must be greater than h_liquid"));
      end if;
      return Fin_If (Check, (Enthalpy - H_Liquid) / (H_Gas - H_Liquid));
   end Equilibrium_Quality;
   function Slip_Quality
     (Alpha : Real; Ph : Properties.Phases; Slip : Real) return Result
   is
      Check : constant Result :=
        Then_Pos (Validation.Fraction ("alpha", Alpha), "slip", Slip);
      A     : constant Real := Alpha * Slip * Ph.Rho_Gas;
   begin
      return Fin_If (Check, A / (A + (1.0 - Alpha) * Ph.Rho_Liquid));
   end Slip_Quality;
   function Slip_Ratio (X, Alpha : Real; Ph : Properties.Phases) return Result
   is
      Check : Result := Validation.Open_Fraction ("x", X);
   begin
      if Check.Success then
         Check := Validation.Open_Fraction ("alpha", Alpha);
      end if;
      return
        Fin_If
          (Check,
           (X * (1.0 - Alpha))
           / ((1.0 - X) * Alpha)
           * (Ph.Rho_Liquid / Ph.Rho_Gas));
   end Slip_Ratio;

   --  Measured overloads: the C exports of the capi crate, through Measured.
   Mn_alpha                  : aliased constant String := "alpha";
   Mn_rho_liquid             : aliased constant String := "rho_liquid";
   Mn_rho_gas                : aliased constant String := "rho_gas";
   Mn_mu_liquid              : aliased constant String := "mu_liquid";
   Mn_mu_gas                 : aliased constant String := "mu_gas";
   Mn_mass_flux              : aliased constant String := "mass_flux";
   Mn_c0                     : aliased constant String := "c0";
   Mn_drift_velocity         : aliased constant String := "drift_velocity";
   Mn_enthalpy               : aliased constant String := "enthalpy";
   Mn_h_liquid               : aliased constant String := "h_liquid";
   Mn_h_gas                  : aliased constant String := "h_gas";
   Names_Drift_Flux_Quality  : constant M.Name_List :=
     [Mn_alpha'Unchecked_Access,
      Mn_rho_liquid'Unchecked_Access,
      Mn_rho_gas'Unchecked_Access,
      Mn_mu_liquid'Unchecked_Access,
      Mn_mu_gas'Unchecked_Access,
      Mn_mass_flux'Unchecked_Access,
      Mn_c0'Unchecked_Access,
      Mn_drift_velocity'Unchecked_Access];
   Names_Equilibrium_Quality : constant M.Name_List :=
     [Mn_enthalpy'Unchecked_Access,
      Mn_h_liquid'Unchecked_Access,
      Mn_h_gas'Unchecked_Access];

   function Drift_Flux_Quality
     (Alpha          : M.Measured;
      Ph             : Measured_Phases;
      Mass_Flux      : M.Measured;
      C0             : M.Measured;
      Drift_Velocity : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Drift_Flux_Quality,
          [Alpha,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           Mass_Flux,
           C0,
           Drift_Velocity],
          M.No_Correlation,
          Names_Drift_Flux_Quality));
   function Drift_Flux_Quality
     (Alpha          : M.Measured;
      Ph             : Measured_Phases;
      Mass_Flux      : M.Measured;
      C0             : M.Measured;
      Drift_Velocity : M.Measured;
      Correlation    : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Drift_Flux_Quality,
          [Alpha,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           Mass_Flux,
           C0,
           Drift_Velocity],
          Correlation,
          Names_Drift_Flux_Quality));
   function Equilibrium_Quality
     (Enthalpy : M.Measured; H_Liquid : M.Measured; H_Gas : M.Measured)
      return M.Outcome
   is (M.Propagate
         (M.Equilibrium_Quality,
          [Enthalpy, H_Liquid, H_Gas],
          M.No_Correlation,
          Names_Equilibrium_Quality));
   function Equilibrium_Quality
     (Enthalpy    : M.Measured;
      H_Liquid    : M.Measured;
      H_Gas       : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Equilibrium_Quality,
          [Enthalpy, H_Liquid, H_Gas],
          Correlation,
          Names_Equilibrium_Quality));
   Mn_slip : aliased constant String := "slip";
   Mn_x : aliased constant String := "x";
   Names_Slip_Quality : constant M.Name_List :=
     [Mn_alpha'Unchecked_Access,
      Mn_rho_liquid'Unchecked_Access,
      Mn_rho_gas'Unchecked_Access,
      Mn_mu_liquid'Unchecked_Access,
      Mn_mu_gas'Unchecked_Access,
      Mn_slip'Unchecked_Access];
   Names_Slip_Ratio : constant M.Name_List :=
     [Mn_x'Unchecked_Access,
      Mn_alpha'Unchecked_Access,
      Mn_rho_liquid'Unchecked_Access,
      Mn_rho_gas'Unchecked_Access,
      Mn_mu_liquid'Unchecked_Access,
      Mn_mu_gas'Unchecked_Access];
   Names_Superficial_Gas_Velocity : constant M.Name_List :=
     [Mn_x'Unchecked_Access,
      Mn_rho_liquid'Unchecked_Access,
      Mn_rho_gas'Unchecked_Access,
      Mn_mu_liquid'Unchecked_Access,
      Mn_mu_gas'Unchecked_Access,
      Mn_mass_flux'Unchecked_Access];
   Names_Superficial_Liquid_Velocity : constant M.Name_List :=
     [Mn_x'Unchecked_Access,
      Mn_rho_liquid'Unchecked_Access,
      Mn_rho_gas'Unchecked_Access,
      Mn_mu_liquid'Unchecked_Access,
      Mn_mu_gas'Unchecked_Access,
      Mn_mass_flux'Unchecked_Access];
   Names_Total_Superficial_Velocity : constant M.Name_List :=
     [Mn_x'Unchecked_Access,
      Mn_rho_liquid'Unchecked_Access,
      Mn_rho_gas'Unchecked_Access,
      Mn_mu_liquid'Unchecked_Access,
      Mn_mu_gas'Unchecked_Access,
      Mn_mass_flux'Unchecked_Access];

   function Slip_Quality
     (Alpha : M.Measured;
      Ph    : Measured_Phases;
      Slip  : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Slip_Quality,
          [Alpha,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           Slip],
          M.No_Correlation,
          Names_Slip_Quality));
   function Slip_Quality
     (Alpha       : M.Measured;
      Ph          : Measured_Phases;
      Slip        : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Slip_Quality,
          [Alpha,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           Slip],
          Correlation,
          Names_Slip_Quality));
   function Slip_Ratio
     (X     : M.Measured;
      Alpha : M.Measured;
      Ph    : Measured_Phases) return M.Outcome
   is (M.Propagate
         (M.Slip_Ratio,
          [X,
           Alpha,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas],
          M.No_Correlation,
          Names_Slip_Ratio));
   function Slip_Ratio
     (X           : M.Measured;
      Alpha       : M.Measured;
      Ph          : Measured_Phases;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Slip_Ratio,
          [X,
           Alpha,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas],
          Correlation,
          Names_Slip_Ratio));
   function Superficial_Gas_Velocity
     (X         : M.Measured;
      Ph        : Measured_Phases;
      Mass_Flux : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Superficial_Gas_Velocity,
          [X,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           Mass_Flux],
          M.No_Correlation,
          Names_Superficial_Gas_Velocity));
   function Superficial_Gas_Velocity
     (X           : M.Measured;
      Ph          : Measured_Phases;
      Mass_Flux   : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Superficial_Gas_Velocity,
          [X,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           Mass_Flux],
          Correlation,
          Names_Superficial_Gas_Velocity));
   function Superficial_Liquid_Velocity
     (X         : M.Measured;
      Ph        : Measured_Phases;
      Mass_Flux : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Superficial_Liquid_Velocity,
          [X,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           Mass_Flux],
          M.No_Correlation,
          Names_Superficial_Liquid_Velocity));
   function Superficial_Liquid_Velocity
     (X           : M.Measured;
      Ph          : Measured_Phases;
      Mass_Flux   : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Superficial_Liquid_Velocity,
          [X,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           Mass_Flux],
          Correlation,
          Names_Superficial_Liquid_Velocity));
   function Total_Superficial_Velocity
     (X         : M.Measured;
      Ph        : Measured_Phases;
      Mass_Flux : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Total_Superficial_Velocity,
          [X,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           Mass_Flux],
          M.No_Correlation,
          Names_Total_Superficial_Velocity));
   function Total_Superficial_Velocity
     (X           : M.Measured;
      Ph          : Measured_Phases;
      Mass_Flux   : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Total_Superficial_Velocity,
          [X,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           Mass_Flux],
          Correlation,
          Names_Total_Superficial_Velocity));
end Ricemath_Fluid_Twophase.Flow;
