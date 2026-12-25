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

   --  Measured overloads: the C exports of the capi crate, through Measured.
   Mn_w                                 : aliased constant String := "w";
   Mn_p0                                : aliased constant String := "p0";
   Mn_rho0                              : aliased constant String := "rho0";
   Mn_rho_liquid                        : aliased constant String :=
     "rho_liquid";
   Mn_rho_gas                           : aliased constant String := "rho_gas";
   Mn_x                                 : aliased constant String := "x";
   Mn_b                                 : aliased constant String := "b";
   Names_Critical_Mass_Flux_Leung       : constant M.Name_List :=
     [Mn_w'Unchecked_Access, Mn_p0'Unchecked_Access, Mn_rho0'Unchecked_Access];
   Names_Critical_Pressure_Ratio_Leung  : constant M.Name_List :=
     [Mn_w'Unchecked_Access];
   Names_Critical_Slip_Ratio_Fauske     : constant M.Name_List :=
     [Mn_rho_liquid'Unchecked_Access, Mn_rho_gas'Unchecked_Access];
   Names_Critical_Slip_Ratio_Moody      : constant M.Name_List :=
     [Mn_rho_liquid'Unchecked_Access, Mn_rho_gas'Unchecked_Access];
   Names_Fitting_Multiplier_Chisholm    : constant M.Name_List :=
     [Mn_x'Unchecked_Access,
      Mn_rho_liquid'Unchecked_Access,
      Mn_rho_gas'Unchecked_Access,
      Mn_b'Unchecked_Access];
   Names_Fitting_Multiplier_Homogeneous : constant M.Name_List :=
     [Mn_x'Unchecked_Access,
      Mn_rho_liquid'Unchecked_Access,
      Mn_rho_gas'Unchecked_Access];

   function Critical_Mass_Flux_Leung
     (W : M.Measured; P0 : M.Measured; Rho0 : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Critical_Mass_Flux_Leung,
          [W, P0, Rho0],
          M.No_Correlation,
          Names_Critical_Mass_Flux_Leung));
   function Critical_Mass_Flux_Leung
     (W           : M.Measured;
      P0          : M.Measured;
      Rho0        : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Critical_Mass_Flux_Leung,
          [W, P0, Rho0],
          Correlation,
          Names_Critical_Mass_Flux_Leung));
   function Critical_Pressure_Ratio_Leung (W : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Critical_Pressure_Ratio_Leung,
          [W],
          M.No_Correlation,
          Names_Critical_Pressure_Ratio_Leung));
   function Critical_Pressure_Ratio_Leung
     (W : M.Measured; Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Critical_Pressure_Ratio_Leung,
          [W],
          Correlation,
          Names_Critical_Pressure_Ratio_Leung));
   function Critical_Slip_Ratio_Fauske
     (Rho_Liquid : M.Measured; Rho_Gas : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Critical_Slip_Ratio_Fauske,
          [Rho_Liquid, Rho_Gas],
          M.No_Correlation,
          Names_Critical_Slip_Ratio_Fauske));
   function Critical_Slip_Ratio_Fauske
     (Rho_Liquid  : M.Measured;
      Rho_Gas     : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Critical_Slip_Ratio_Fauske,
          [Rho_Liquid, Rho_Gas],
          Correlation,
          Names_Critical_Slip_Ratio_Fauske));
   function Critical_Slip_Ratio_Moody
     (Rho_Liquid : M.Measured; Rho_Gas : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Critical_Slip_Ratio_Moody,
          [Rho_Liquid, Rho_Gas],
          M.No_Correlation,
          Names_Critical_Slip_Ratio_Moody));
   function Critical_Slip_Ratio_Moody
     (Rho_Liquid  : M.Measured;
      Rho_Gas     : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Critical_Slip_Ratio_Moody,
          [Rho_Liquid, Rho_Gas],
          Correlation,
          Names_Critical_Slip_Ratio_Moody));
   function Fitting_Multiplier_Chisholm
     (X          : M.Measured;
      Rho_Liquid : M.Measured;
      Rho_Gas    : M.Measured;
      B          : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Fitting_Multiplier_Chisholm,
          [X, Rho_Liquid, Rho_Gas, B],
          M.No_Correlation,
          Names_Fitting_Multiplier_Chisholm));
   function Fitting_Multiplier_Chisholm
     (X           : M.Measured;
      Rho_Liquid  : M.Measured;
      Rho_Gas     : M.Measured;
      B           : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Fitting_Multiplier_Chisholm,
          [X, Rho_Liquid, Rho_Gas, B],
          Correlation,
          Names_Fitting_Multiplier_Chisholm));
   function Fitting_Multiplier_Homogeneous
     (X : M.Measured; Rho_Liquid : M.Measured; Rho_Gas : M.Measured)
      return M.Outcome
   is (M.Propagate
         (M.Fitting_Multiplier_Homogeneous,
          [X, Rho_Liquid, Rho_Gas],
          M.No_Correlation,
          Names_Fitting_Multiplier_Homogeneous));
   function Fitting_Multiplier_Homogeneous
     (X           : M.Measured;
      Rho_Liquid  : M.Measured;
      Rho_Gas     : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Fitting_Multiplier_Homogeneous,
          [X, Rho_Liquid, Rho_Gas],
          Correlation,
          Names_Fitting_Multiplier_Homogeneous));
end Ricemath_Fluid_Twophase.Critical_Fittings;
