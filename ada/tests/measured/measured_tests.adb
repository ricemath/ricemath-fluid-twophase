--  Measured overloads of Void_Slip against the C _propagate exports.
--  Build: ada/tests/measured/measured_tests.gpr (needs the capi static library).
with Ada.Command_Line;
with Ada.Text_IO;
with Ricemath_Fluid_Twophase;
with Ricemath_Fluid_Twophase.Measured;
with Ricemath_Fluid_Twophase.Void_Slip;
with Ricemath_Fluid_Twophase.Separated;
with Ricemath_Fluid_Twophase.Boiling_Condensation;
with Ricemath_Fluid_Twophase.Chisholm;
with Ricemath_Fluid_Twophase.Critical_Fittings;
with Ricemath_Fluid_Twophase.Void_Drift;
with Ricemath_Fluid_Twophase.Flow;
with Ricemath_Fluid_Twophase.Gradient;
with Ricemath_Fluid_Twophase.Friedel;

procedure Measured_Tests is
   package RFT renames Ricemath_Fluid_Twophase;
   package P64 is new RFT.Phases (Long_Float);
   package V64 is new RFT.Void_Slip (Long_Float, P64);
   package SE is new RFT.Separated (Long_Float, P64);
   package BC is new RFT.Boiling_Condensation (Long_Float);
   package CH is new RFT.Chisholm (Long_Float);
   package CF is new RFT.Critical_Fittings (Long_Float);
   package VD is new RFT.Void_Drift (Long_Float, P64);
   package FL is new RFT.Flow (Long_Float, P64);
   package GR is new RFT.Gradient (Long_Float, P64);
   package FR is new RFT.Friedel (Long_Float, P64);
   package M renames RFT.Measured;
   use type M.Note_Kind;
   use type RFT.Error_Kind;

   Failures : Natural := 0;

   procedure Check (Ok : Boolean; Name : String) is
   begin
      if not Ok then
         Failures := Failures + 1;
         Ada.Text_IO.Put_Line ("FAIL: " & Name);
      end if;
   end Check;

   Ph_Plain : constant P64.Phases_Result :=
     P64.New_Phases (1000.0, 1.2, 1.0e-3, 1.8e-5);

   function Exact_Phases return M.Measured_Phases
   is (Rho_Liquid => M.Exact (1000.0),
       Rho_Gas    => M.Exact (1.2),
       Mu_Liquid  => M.Exact (1.0e-3),
       Mu_Gas     => M.Exact (1.8e-5));

   function Noisy_Phases return M.Measured_Phases
   is (Rho_Liquid => (1000.0, 5.0),
       Rho_Gas    => (1.2, 0.01),
       Mu_Liquid  => (1.0e-3, 1.0e-5),
       Mu_Gas     => (1.8e-5, 1.0e-7));

   --  One new measured form: same value bits as the plain call, one gradient
   --  entry for each input (N), and std_dev zero when all inputs are exact.
   procedure Same
     (Label : String; Ok : Boolean; Plain : Long_Float;
      R     : M.Outcome; N : Positive) is
   begin
      Check (Ok and then R.Success, Label & ": both succeed");
      if Ok and then R.Success then
         --  The Ada plain code and the Rust core use different pow and cbrt
         --  routines for a few functions: those agree to 4 ulp, not bit for bit.
         Check
           (M.Value (R.Data) = Plain
            or else
              (Label in "cooper_pool_boiling_htc" | "critical_slip_ratio_moody"
               and then abs (M.Value (R.Data) - Plain)
                        <= 8.0 * Long_Float'Epsilon * abs Plain),
            Label & ": value bits equal plain");
         Check (M.Gradient (R.Data)'Length = N, Label & ": gradient length");
      end if;
   end Same;

   Ph : constant P64.Phases := Ph_Plain.Value;
   MP : constant M.Measured_Phases := Exact_Phases;
   function E (V : Long_Float) return M.Measured renames M.Exact;

   function Names return M.Name_List is (V64.Input_Names);

   Plain : constant V64.Result := V64.Zivi_Void_Fraction (0.3, Ph_Plain.Value);
begin
   Check (Ph_Plain.Success and then Plain.Success, "plain call");

   --  Plain literal calls need no qualified expression and keep working.
   declare
      Again : constant V64.Result :=
        V64.Zivi_Void_Fraction (0.3, Ph_Plain.Value);
   begin
      Check (Again.Value = Plain.Value, "plain call is stable");
   end;

   --  Measured value equals the plain value bit for bit; gradient has 5 terms.
   declare
      R : constant M.Outcome :=
        V64.Zivi_Void_Fraction ((0.3, 0.01), Noisy_Phases);
   begin
      Check (R.Success, "measured call succeeds");
      Check (M.Value (R.Data) = Plain.Value, "value bits equal plain");
      Check (M.Std_Dev (R.Data) > 0.0, "std_dev positive");
      Check (M.Gradient (R.Data)'Length = 5, "gradient length");
      Check (M.Gradient (R.Data) (1) > 0.0, "d alpha / d x positive");
      Ada.Text_IO.Put_Line (M.Image (R.Data, Names));
   end;

   --  All inputs exact: std_dev is zero.
   declare
      R : constant M.Outcome :=
        V64.Smith_Void_Fraction (M.Exact (0.3), Exact_Phases);
   begin
      Check (R.Success and then M.Std_Dev (R.Data) = 0.0, "all exact");
   end;

   --  Identity correlation given explicitly equals the default.
   declare
      Id : M.Correlation_Matrix (1 .. 5, 1 .. 5) := [others => [others => 0.0]];
   begin
      for I in Id'Range (1) loop
         Id (I, I) := 1.0;
      end loop;
      declare
         A : constant M.Outcome :=
           V64.Baroczy_Void_Fraction ((0.3, 0.01), Noisy_Phases);
         B : constant M.Outcome :=
           V64.Baroczy_Void_Fraction ((0.3, 0.01), Noisy_Phases, Id);
      begin
         Check (M.Std_Dev (A.Data) = M.Std_Dev (B.Data), "identity default");
      end;
   end;

   --  A negative std_dev raises an error that names std_dev.
   declare
      R : constant M.Outcome :=
        V64.Zivi_Void_Fraction ((0.3, -1.0), Exact_Phases);
   begin
      Check (not R.Success, "negative std_dev fails");
      if not R.Success then
         Check (R.Failure.Kind = RFT.Invalid_Input
                and then RFT.To_String (R.Failure.Name) = "std_dev",
                "error names std_dev");
      end if;
   end;

   --  Nominal x out of range keeps the plain error reason.
   declare
      R : constant M.Outcome :=
        V64.Zivi_Void_Fraction (M.Exact (1.5), Exact_Phases);
      P : constant V64.Result := V64.Zivi_Void_Fraction (1.5, Ph_Plain.Value);
   begin
      Check (not R.Success and then not P.Success, "x out of range fails");
      if not R.Success and then not P.Success then
         Check (RFT.Message (R.Failure) = RFT.Message (P.Fault),
                "same error as the plain call");
      end if;
   end;

   --  Two standard deviations leave [0, 1]: near_limit on x, full result.
   declare
      R : constant M.Outcome :=
        V64.Zivi_Void_Fraction ((0.99, 0.01), Exact_Phases);
   begin
      Check (R.Success, "near limit succeeds");
      if R.Success then
         Check (M.Note_Of (R.Data).Kind = M.Near_Limit
                and then M.Note_Of (R.Data).Input = 1,
                "near_limit names x");
         Ada.Text_IO.Put_Line (M.Image (R.Data, Names));
      end if;
   end;

   --  The 24 new forms (first half of the missing names).
   declare
      A : constant SE.Result := SE.Acceleration_Pressure_Change (300.0, 0.1, 0.5, Ph, 0.3, 0.8, Ph);
      B : constant SE.Result := SE.Gas_Velocity (0.3, 0.8, Ph, 300.0);
      C : constant BC.Result := BC.Chen_Enhancement_Factor (2.0);
      D : constant BC.Result := BC.Chen_Suppression_Factor (5.0e4);
      F : constant BC.Result := BC.Cooper_Pool_Boiling_Htc (0.1, 1.0, 100.0, 1.0e4);
      G : constant CH.Result := CH.Chisholm_B_Coefficient (5.0, 300.0);
      H : constant CH.Result := CH.Chisholm_B_Gradient (0.3, 1000.0, 5000.0, 300.0);
      I : constant CH.Result := CH.Chisholm_B_Multiplier (0.3, 1000.0, 5000.0, 300.0);
      J : constant CH.Result := CH.Chisholm_Gas_Multiplier (2.0, 20.0);
      K : constant CH.Result := CH.Chisholm_Liquid_Multiplier (2.0, 20.0);
   begin
      Same ("acceleration_pressure_change", A.Success, A.Value,
            SE.Acceleration_Pressure_Change
              (E (300.0), E (0.1), E (0.5), MP, E (0.3), E (0.8), MP), 13);
      Same ("gas_velocity", B.Success, B.Value,
            SE.Gas_Velocity (E (0.3), E (0.8), MP, E (300.0)), 7);
      Same ("chen_enhancement_factor", C.Success, C.Value,
            BC.Chen_Enhancement_Factor (E (2.0)), 1);
      Same ("chen_suppression_factor", D.Success, D.Value,
            BC.Chen_Suppression_Factor (E (5.0e4)), 1);
      Same ("cooper_pool_boiling_htc", F.Success, F.Value,
            BC.Cooper_Pool_Boiling_Htc (E (0.1), E (1.0), E (100.0), E (1.0e4)), 4);
      Same ("chisholm_b_coefficient", G.Success, G.Value,
            CH.Chisholm_B_Coefficient (E (5.0), E (300.0)), 2);
      Same ("chisholm_b_gradient", H.Success, H.Value,
            CH.Chisholm_B_Gradient (E (0.3), E (1000.0), E (5000.0), E (300.0)), 4);
      Same ("chisholm_b_multiplier", I.Success, I.Value,
            CH.Chisholm_B_Multiplier (E (0.3), E (1000.0), E (5000.0), E (300.0)), 4);
      Same ("chisholm_gas_multiplier", J.Success, J.Value,
            CH.Chisholm_Gas_Multiplier (E (2.0), E (20.0)), 2);
      Same ("chisholm_liquid_multiplier", K.Success, K.Value,
            CH.Chisholm_Liquid_Multiplier (E (2.0), E (20.0)), 2);
   end;
   declare
      A : constant CF.Result := CF.Critical_Mass_Flux_Leung (1.5, 1.0e6, 500.0);
      B : constant CF.Result := CF.Critical_Pressure_Ratio_Leung (1.5);
      C : constant CF.Result := CF.Critical_Slip_Ratio_Fauske (1000.0, 1.2);
      D : constant CF.Result := CF.Critical_Slip_Ratio_Moody (1000.0, 1.2);
      F : constant CF.Result := CF.Fitting_Multiplier_Chisholm (0.3, 1000.0, 1.2, 1.0);
      G : constant CF.Result := CF.Fitting_Multiplier_Homogeneous (0.3, 1000.0, 1.2);
      H : constant VD.Result := VD.Dix_Void_Fraction (0.3, Ph, 0.07, 300.0, 9.81);
      I : constant VD.Result := VD.Drift_Flux_Void_Fraction (0.3, Ph, 300.0, 1.2, 0.2);
      J : constant VD.Result := VD.Gregory_Scott_Void_Fraction (0.3, Ph);
   begin
      Same ("critical_mass_flux_leung", A.Success, A.Value,
            CF.Critical_Mass_Flux_Leung (E (1.5), E (1.0e6), E (500.0)), 3);
      Same ("critical_pressure_ratio_leung", B.Success, B.Value,
            CF.Critical_Pressure_Ratio_Leung (E (1.5)), 1);
      Same ("critical_slip_ratio_fauske", C.Success, C.Value,
            CF.Critical_Slip_Ratio_Fauske (E (1000.0), E (1.2)), 2);
      Same ("critical_slip_ratio_moody", D.Success, D.Value,
            CF.Critical_Slip_Ratio_Moody (E (1000.0), E (1.2)), 2);
      Same ("fitting_multiplier_chisholm", F.Success, F.Value,
            CF.Fitting_Multiplier_Chisholm (E (0.3), E (1000.0), E (1.2), E (1.0)), 4);
      Same ("fitting_multiplier_homogeneous", G.Success, G.Value,
            CF.Fitting_Multiplier_Homogeneous (E (0.3), E (1000.0), E (1.2)), 3);
      Same ("dix_void_fraction", H.Success, H.Value,
            VD.Dix_Void_Fraction (E (0.3), MP, E (0.07), E (300.0), E (9.81)), 8);
      Same ("drift_flux_void_fraction", I.Success, I.Value,
            VD.Drift_Flux_Void_Fraction (E (0.3), MP, E (300.0), E (1.2), E (0.2)), 8);
      Same ("gregory_scott_void_fraction", J.Success, J.Value,
            VD.Gregory_Scott_Void_Fraction (E (0.3), MP), 5);
   end;
   declare
      A : constant FL.Result := FL.Drift_Flux_Quality (0.5, Ph, 300.0, 1.2, 0.2);
      B : constant FL.Result := FL.Equilibrium_Quality (2.0e5, 1.0e5, 1.5e6);
      C : constant GR.Result := GR.Friction_Gradient (0.02, 300.0, 0.02, 1000.0);
      D : constant GR.Result := GR.Gronnerud_Gradient (0.3, Ph, 1000.0, 300.0, 0.02, 9.81);
      F : constant FR.Result :=
        FR.Friedel_Multiplier (0.3, Ph, 0.07, 300.0, 0.02, 0.03, 0.02, 9.81);
   begin
      Same ("drift_flux_quality", A.Success, A.Value,
            FL.Drift_Flux_Quality (E (0.5), MP, E (300.0), E (1.2), E (0.2)), 8);
      Same ("equilibrium_quality", B.Success, B.Value,
            FL.Equilibrium_Quality (E (2.0e5), E (1.0e5), E (1.5e6)), 3);
      Same ("friction_gradient", C.Success, C.Value,
            GR.Friction_Gradient (E (0.02), E (300.0), E (0.02), E (1000.0)), 4);
      Same ("gronnerud_gradient", D.Success, D.Value,
            GR.Gronnerud_Gradient
              (E (0.3), MP, E (1000.0), E (300.0), E (0.02), E (9.81)), 9);
      Same ("friedel_multiplier", F.Success, F.Value,
            FR.Friedel_Multiplier
              (E (0.3), MP, E (0.07), E (300.0), E (0.02), E (0.03), E (0.02), E (9.81)), 11);
   end;

   --  Correlated case: a full correlation matrix changes the std_dev.
   declare
      Rho : constant M.Correlation_Matrix (1 .. 2, 1 .. 2) :=
        [[1.0, 0.9], [0.9, 1.0]];
      Ind : constant M.Outcome :=
        CF.Critical_Slip_Ratio_Fauske ((1000.0, 20.0), (1.2, 0.05));
      Cor : constant M.Outcome :=
        CF.Critical_Slip_Ratio_Fauske ((1000.0, 20.0), (1.2, 0.05), Rho);
   begin
      Check (Ind.Success and then Cor.Success, "correlated call succeeds");
      if Ind.Success and then Cor.Success then
         Check (M.Std_Dev (Ind.Data) /= M.Std_Dev (Cor.Data),
                "correlation changes std_dev");
         Check (M.Value (Ind.Data) = M.Value (Cor.Data), "correlation keeps value");
      end if;
   end;

   --  Near limit: two std_devs leave [0, 1] for x of a new form.
   declare
      R : constant M.Outcome :=
        VD.Gregory_Scott_Void_Fraction ((0.99, 0.01), MP);
   begin
      Check (R.Success, "gregory_scott near limit succeeds");
      if R.Success then
         Check (M.Note_Of (R.Data).Kind = M.Near_Limit
                and then M.Note_Of (R.Data).Input = 1,
                "gregory_scott near_limit names x");
      end if;
   end;

   if Failures = 0 then
      Ada.Text_IO.Put_Line ("measured tests: ok");
   else
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Measured_Tests;
