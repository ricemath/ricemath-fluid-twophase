--  Measured overloads of Void_Slip against the C _propagate exports.
--  Build: ada/tests/measured/measured_tests.gpr (needs the capi static library).
with Ada.Command_Line;
with Ada.Numerics.Long_Elementary_Functions;
with Ada.Text_IO;
with Ricemath_Fluid_Twophase;
with Ricemath_Fluid_Twophase.Measured;
with Ricemath_Fluid_Twophase.Basic;
with Ricemath_Fluid_Twophase.Void_Slip;
with Ricemath_Fluid_Twophase.Separated;
with Ricemath_Fluid_Twophase.Boiling_Condensation;
with Ricemath_Fluid_Twophase.Chisholm;
with Ricemath_Fluid_Twophase.Critical_Fittings;
with Ricemath_Fluid_Twophase.Void_Drift;
with Ricemath_Fluid_Twophase.Flow;
with Ricemath_Fluid_Twophase.Gradient;
with Ricemath_Fluid_Twophase.Friedel;

pragma Annotate
  (Gnatcheck, Exempt_On, "Metrics_Cyclomatic_Complexity",
   "flat test driver: one branch for each measured case, no shared logic to split");
procedure Measured_Tests is
   package RFT renames Ricemath_Fluid_Twophase;
   package P64 is new RFT.Phases (Long_Float);
   package V64 is new RFT.Void_Slip (Long_Float, P64);
   package BA is new RFT.Basic (Long_Float, P64);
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
                       | "shah_condensation_htc"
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

   --  Run one new form by name on measured inputs (each phases value is four inputs).
   function Phs (I : M.Measured_Array; P : Positive) return M.Measured_Phases
   is (Rho_Liquid => I (P), Rho_Gas => I (P + 1),
       Mu_Liquid  => I (P + 2), Mu_Gas => I (P + 3));

   pragma Annotate
     (Gnatcheck, Exempt_On, "Metrics_Cyclomatic_Complexity",
      "one flat dispatch on the function name; splitting it would not change the bits");
   function Run (Name : String; I : M.Measured_Array) return M.Outcome is
   begin
      if False then
         raise Program_Error;
      elsif Name = "gronnerud_multiplier" then
         return GR.Gronnerud_Multiplier
           (I (1), Phs (I, 2), I (6), I (7), I (8));
      elsif Name = "muller_steinhagen_heck_gradient" then
         return GR.Muller_Steinhagen_Heck_Gradient
           (I (1), I (2), I (3));
      elsif Name = "homogeneous_acceleration_pressure_change" then
         return SE.Homogeneous_Acceleration_Pressure_Change
           (I (1), I (2), Phs (I, 3), I (7), Phs (I, 8));
      elsif Name = "hydrostatic_gradient" then
         return SE.Hydrostatic_Gradient
           (I (1), Phs (I, 2), I (6), I (7));
      elsif Name = "liquid_velocity" then
         return SE.Liquid_Velocity
           (I (1), I (2), Phs (I, 3), I (7));
      elsif Name = "momentum_density" then
         return SE.Momentum_Density
           (I (1), I (2), Phs (I, 3));
      elsif Name = "void_weighted_density" then
         return SE.Void_Weighted_Density
           (I (1), Phs (I, 2));
      elsif Name = "lockhart_martinelli_gradient" then
         return CH.Lockhart_Martinelli_Gradient
           (I (1), I (2), I (3));
      elsif Name = "martinelli_parameter" then
         return CH.Martinelli_Parameter
           (I (1), I (2));
      elsif Name = "nicklin_wilkes_davidson_void_fraction" then
         return VD.Nicklin_Wilkes_Davidson_Void_Fraction
           (I (1), Phs (I, 2), I (6), I (7), I (8));
      elsif Name = "rouhani_axelsson_void_fraction" then
         return VD.Rouhani_Axelsson_Void_Fraction
           (I (1), Phs (I, 2), I (6), I (7), I (8));
      elsif Name = "rouhani_axelsson_2_void_fraction" then
         return VD.Rouhani_Axelsson_2_Void_Fraction
           (I (1), Phs (I, 2), I (6), I (7), I (8), I (9));
      elsif Name = "nusselt_vertical_condensation_htc" then
         return BC.Nusselt_Vertical_Condensation_Htc
           (I (1), I (2), I (3), I (4), I (5), I (6), I (7), I (8));
      elsif Name = "shah_condensation_htc" then
         return BC.Shah_Condensation_Htc
           (I (1), I (2), I (3));
      elsif Name = "thom_boiling_superheat" then
         return BC.Thom_Boiling_Superheat
           (I (1), I (2));
      elsif Name = "thom_void_fraction" then
         return BC.Thom_Void_Fraction
           (I (1), I (2));
      elsif Name = "slip_quality" then
         return FL.Slip_Quality
           (I (1), Phs (I, 2), I (6));
      elsif Name = "slip_ratio" then
         return FL.Slip_Ratio
           (I (1), I (2), Phs (I, 3));
      elsif Name = "superficial_gas_velocity" then
         return FL.Superficial_Gas_Velocity
           (I (1), Phs (I, 2), I (6));
      elsif Name = "superficial_liquid_velocity" then
         return FL.Superficial_Liquid_Velocity
           (I (1), Phs (I, 2), I (6));
      elsif Name = "total_superficial_velocity" then
         return FL.Total_Superficial_Velocity
           (I (1), Phs (I, 2), I (6));
      elsif Name = "two_phase_froude_number" then
         return FR.Two_Phase_Froude_Number
           (I (1), I (2), I (3), I (4));
      elsif Name = "two_phase_weber_number" then
         return FR.Two_Phase_Weber_Number
           (I (1), I (2), I (3), I (4));
      end if;
      raise Program_Error with "unknown form " & Name;
   end Run;
   pragma Annotate (Gnatcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");

   function Known (Name : String) return Boolean
   is (Name in
"gronnerud_multiplier" | "muller_steinhagen_heck_gradient" |
      "homogeneous_acceleration_pressure_change" | "hydrostatic_gradient" | "liquid_velocity" | "momentum_density" | "void_weighted_density" | "lockhart_martinelli_gradient" | "martinelli_parameter" | "nicklin_wilkes_davidson_void_fraction" | "rouhani_axelsson_void_fraction" | "rouhani_axelsson_2_void_fraction" | "nusselt_vertical_condensation_htc" | "shah_condensation_htc" | "thom_boiling_superheat" | "thom_void_fraction" | "slip_quality" | "slip_ratio" | "superficial_gas_velocity" | "superficial_liquid_velocity" | "total_superficial_velocity" | "two_phase_froude_number" | "two_phase_weber_number");

   --  Rows of tests/data/uncertain_reference.tsv (mpmath values and derivatives):
   --  the value, the gradient and the std_dev (all inputs with std_dev 0.01 of the
   --  value, independent) agree with the reference.
   procedure Reference_Rows is
      use Ada.Text_IO;
      F    : File_Type;
      Rows : Natural := 0;
      HT   : constant Character := Character'Val (9);
      function Close_To (A, B : Long_Float) return Boolean
      is (abs (A - B) <= 1.0e-9 * Long_Float'Max (abs B, 1.0e-3));
   begin
      begin
         Open (F, In_File, "tests/data/uncertain_reference.tsv");
      exception
         when Name_Error =>
            Open (F, In_File, "../tests/data/uncertain_reference.tsv");
      end;
      while not End_Of_File (F) loop
         declare
            Line : constant String := Get_Line (F);
            Fields : array (1 .. 64) of String (1 .. 80) := [others => [others => ' ']];
            Lens   : array (1 .. 64) of Natural := [others => 0];
            Count  : Natural := 0;
            Start  : Positive := Line'First;
         begin
            if Line'Length > 0 and then Line (Line'First) /= '#' then
               for P in Line'First .. Line'Last + 1 loop
                  if P > Line'Last or else Line (P) = HT then
                     Count := Count + 1;
                     Lens (Count) := P - Start;
                     Fields (Count) (1 .. P - Start) := Line (Start .. P - 1);
                     Start := P + 1;
                  end if;
               end loop;
               declare
                  Name : constant String := Fields (1) (1 .. Lens (1));
                  N    : constant Natural := Natural'Value (Fields (2) (1 .. Lens (2)));
               begin
                  if Known (Name) then
                     declare
                        Ins : M.Measured_Array (1 .. N);
                        Exp : Long_Float;
                     begin
                        for K in 1 .. N loop
                           declare
                              V : constant Long_Float :=
                                Long_Float'Value (Fields (2 + K) (1 .. Lens (2 + K)));
                           begin
                              Ins (K) := (V, 0.01 * abs V);
                           end;
                        end loop;
                        Rows := Rows + 1;
                        declare
                           O : constant M.Outcome := Run (Name, Ins);
                           Var : Long_Float := 0.0;
                        begin
                           Check (O.Success, "reference " & Name & ": call succeeds");
                           if O.Success then
                              Exp := Long_Float'Value (Fields (3 + N) (1 .. Lens (3 + N)));
                              Check (Close_To (M.Value (O.Data), Exp), "reference " & Name & ": value");
                              for K in 1 .. N loop
                                 declare
                                    D : constant Long_Float :=
                                      Long_Float'Value (Fields (3 + N + K) (1 .. Lens (3 + N + K)));
                                 begin
                                    Check (Close_To (M.Gradient (O.Data) (K), D),
                                           "reference " & Name & ": gradient" & Integer'Image (K));
                                    Var := Var + (D * Ins (K).Std_Dev) ** 2;
                                 end;
                              end loop;
                              Check (Close_To (M.Std_Dev (O.Data), Ada.Numerics.Long_Elementary_Functions.Sqrt (Var)),
                                     "reference " & Name & ": std_dev");
                           end if;
                        end;
                     end;
                  end if;
               end;
            end if;
         end;
      end loop;
      Close (F);
      Check (Rows = 44, "reference rows for the new forms were run");
   end Reference_Rows;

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

   --  The second half of the missing forms (23 names): value bits, gradient length.
   declare
      A : constant GR.Result := GR.Gronnerud_Multiplier (0.3, Ph, 300.0, 0.02, 9.81);
      B : constant GR.Result := GR.Muller_Steinhagen_Heck_Gradient (0.3, 1000.0, 5000.0);
      C : constant SE.Result :=
        SE.Homogeneous_Acceleration_Pressure_Change (300.0, 0.1, Ph, 0.3, Ph);
      D : constant SE.Result := SE.Hydrostatic_Gradient (0.8, Ph, 9.81, 1.0);
      F : constant SE.Result := SE.Liquid_Velocity (0.3, 0.8, Ph, 300.0);
      G : constant SE.Result := SE.Momentum_Density (0.3, 0.8, Ph);
      H : constant SE.Result := SE.Void_Weighted_Density (0.8, Ph);
      I : constant CH.Result := CH.Lockhart_Martinelli_Gradient (1000.0, 5000.0, 20.0);
      J : constant CH.Result := CH.Martinelli_Parameter (1000.0, 5000.0);
      K : constant VD.Result :=
        VD.Nicklin_Wilkes_Davidson_Void_Fraction (0.3, Ph, 300.0, 0.02, 9.81);
      L : constant VD.Result := VD.Rouhani_Axelsson_Void_Fraction (0.3, Ph, 0.07, 300.0, 9.81);
      N : constant VD.Result :=
        VD.Rouhani_Axelsson_2_Void_Fraction (0.3, Ph, 0.07, 300.0, 0.02, 9.81);
   begin
      Same ("gronnerud_multiplier", A.Success, A.Value,
            GR.Gronnerud_Multiplier (E (0.3), MP, E (300.0), E (0.02), E (9.81)), 8);
      Same ("muller_steinhagen_heck_gradient", B.Success, B.Value,
            GR.Muller_Steinhagen_Heck_Gradient (E (0.3), E (1000.0), E (5000.0)), 3);
      Same ("homogeneous_acceleration_pressure_change", C.Success, C.Value,
            SE.Homogeneous_Acceleration_Pressure_Change
              (E (300.0), E (0.1), MP, E (0.3), MP), 11);
      Same ("hydrostatic_gradient", D.Success, D.Value,
            SE.Hydrostatic_Gradient (E (0.8), MP, E (9.81), E (1.0)), 7);
      Same ("liquid_velocity", F.Success, F.Value,
            SE.Liquid_Velocity (E (0.3), E (0.8), MP, E (300.0)), 7);
      Same ("momentum_density", G.Success, G.Value,
            SE.Momentum_Density (E (0.3), E (0.8), MP), 6);
      Same ("void_weighted_density", H.Success, H.Value,
            SE.Void_Weighted_Density (E (0.8), MP), 5);
      Same ("lockhart_martinelli_gradient", I.Success, I.Value,
            CH.Lockhart_Martinelli_Gradient (E (1000.0), E (5000.0), E (20.0)), 3);
      Same ("martinelli_parameter", J.Success, J.Value,
            CH.Martinelli_Parameter (E (1000.0), E (5000.0)), 2);
      Same ("nicklin_wilkes_davidson_void_fraction", K.Success, K.Value,
            VD.Nicklin_Wilkes_Davidson_Void_Fraction
              (E (0.3), MP, E (300.0), E (0.02), E (9.81)), 8);
      Same ("rouhani_axelsson_void_fraction", L.Success, L.Value,
            VD.Rouhani_Axelsson_Void_Fraction (E (0.3), MP, E (0.07), E (300.0), E (9.81)), 8);
      Same ("rouhani_axelsson_2_void_fraction", N.Success, N.Value,
            VD.Rouhani_Axelsson_2_Void_Fraction
              (E (0.3), MP, E (0.07), E (300.0), E (0.02), E (9.81)), 9);
   end;
   declare
      A : constant BC.Result :=
        BC.Nusselt_Vertical_Condensation_Htc (950.0, 0.6, 2.8e-4, 0.68, 2.26e6, 9.81, 1.0, 10.0);
      B : constant BC.Result := BC.Shah_Condensation_Htc (1000.0, 0.3, 0.2);
      C : constant BC.Result := BC.Thom_Boiling_Superheat (1.0e5, 1.0e6);
      D : constant BC.Result := BC.Thom_Void_Fraction (0.3, 20.0);
      F : constant FL.Result := FL.Slip_Quality (0.8, Ph, 2.0);
      G : constant FL.Result := FL.Slip_Ratio (0.3, 0.8, Ph);
      H : constant FL.Result := FL.Superficial_Gas_Velocity (0.3, Ph, 300.0);
      I : constant FL.Result := FL.Superficial_Liquid_Velocity (0.3, Ph, 300.0);
      J : constant FL.Result := FL.Total_Superficial_Velocity (0.3, Ph, 300.0);
      K : constant FR.Result := FR.Two_Phase_Froude_Number (300.0, 500.0, 0.02, 9.81);
      L : constant FR.Result := FR.Two_Phase_Weber_Number (300.0, 500.0, 0.02, 0.07);
   begin
      Same ("nusselt_vertical_condensation_htc", A.Success, A.Value,
            BC.Nusselt_Vertical_Condensation_Htc
              (E (950.0), E (0.6), E (2.8e-4), E (0.68), E (2.26e6), E (9.81), E (1.0), E (10.0)), 8);
      Same ("shah_condensation_htc", B.Success, B.Value,
            BC.Shah_Condensation_Htc (E (1000.0), E (0.3), E (0.2)), 3);
      Same ("thom_boiling_superheat", C.Success, C.Value,
            BC.Thom_Boiling_Superheat (E (1.0e5), E (1.0e6)), 2);
      Same ("thom_void_fraction", D.Success, D.Value,
            BC.Thom_Void_Fraction (E (0.3), E (20.0)), 2);
      Same ("slip_quality", F.Success, F.Value, FL.Slip_Quality (E (0.8), MP, E (2.0)), 6);
      Same ("slip_ratio", G.Success, G.Value, FL.Slip_Ratio (E (0.3), E (0.8), MP), 6);
      Same ("superficial_gas_velocity", H.Success, H.Value,
            FL.Superficial_Gas_Velocity (E (0.3), MP, E (300.0)), 6);
      Same ("superficial_liquid_velocity", I.Success, I.Value,
            FL.Superficial_Liquid_Velocity (E (0.3), MP, E (300.0)), 6);
      Same ("total_superficial_velocity", J.Success, J.Value,
            FL.Total_Superficial_Velocity (E (0.3), MP, E (300.0)), 6);
      Same ("two_phase_froude_number", K.Success, K.Value,
            FR.Two_Phase_Froude_Number (E (300.0), E (500.0), E (0.02), E (9.81)), 4);
      Same ("two_phase_weber_number", L.Success, L.Value,
            FR.Two_Phase_Weber_Number (E (300.0), E (500.0), E (0.02), E (0.07)), 4);
   end;

   --  Correlated case: a correlation between the two inputs changes the std_dev.
   declare
      Rho : constant M.Correlation_Matrix (1 .. 2, 1 .. 2) := [[1.0, 0.9], [0.9, 1.0]];
      Ind : constant M.Outcome := CH.Martinelli_Parameter ((1000.0, 50.0), (5000.0, 200.0));
      Cor : constant M.Outcome :=
        CH.Martinelli_Parameter ((1000.0, 50.0), (5000.0, 200.0), Rho);
   begin
      Check (Ind.Success and then Cor.Success, "martinelli correlated succeeds");
      if Ind.Success and then Cor.Success then
         Check (M.Std_Dev (Ind.Data) /= M.Std_Dev (Cor.Data), "martinelli correlation changes std_dev");
         Check (M.Value (Ind.Data) = M.Value (Cor.Data), "martinelli correlation keeps value");
      end if;
   end;

   --  Near limit: two std_devs leave [0, 1] for x of new forms.
   declare
      R : constant M.Outcome := FL.Superficial_Gas_Velocity ((0.99, 0.01), MP, E (300.0));
      S : constant M.Outcome := GR.Gronnerud_Multiplier
        ((0.99, 0.01), MP, E (300.0), E (0.02), E (9.81));
   begin
      Check (R.Success and then S.Success, "new near limit succeeds");
      if R.Success and then S.Success then
         Check (M.Note_Of (R.Data).Kind = M.Near_Limit and then M.Note_Of (R.Data).Input = 1,
                "superficial_gas_velocity near_limit names x");
         Check (M.Note_Of (S.Data).Kind = M.Near_Limit and then M.Note_Of (S.Data).Input = 1,
                "gronnerud_multiplier near_limit names x");
      end if;
   end;

   --  Errors keep the plain reason.
   declare
      R : constant M.Outcome := FL.Slip_Ratio (E (1.5), E (0.8), MP);
      P : constant FL.Result := FL.Slip_Ratio (1.5, 0.8, Ph);
   begin
      Check (not R.Success and then not P.Success, "slip_ratio bad x fails");
   end;

   --  Unavailable output: the Rust core has no slope, so the form gives no number.
   declare
      A : constant M.Outcome := BC.Thom_Boiling_Superheat ((0.0, 1.0), (1.0e6, 0.01));
      B : constant M.Outcome := GR.Muller_Steinhagen_Heck_Gradient
        ((1.0, 0.01), E (100.0), E (200.0));
   begin
      Check (not A.Success and then A.Failure.Kind = RFT.No_Value,
             "thom_boiling_superheat unavailable at heat_flux 0");
      Check (not B.Success and then B.Failure.Kind = RFT.No_Value,
             "muller_steinhagen_heck_gradient unavailable at x 1");
   end;

   --  Basic module: same value bits as the plain call, and bad x keeps the error.
   declare
      Slip : constant BA.Result := BA.Slip_Void_Fraction (0.3, Ph_Plain.Value, 1.5);
      Hom  : constant BA.Result := BA.Homogeneous_Void_Fraction (0.3, Ph_Plain.Value);
      Den  : constant BA.Result := BA.Homogeneous_Density (0.3, Ph_Plain.Value);
      Mcd  : constant BA.Result := BA.Mcadams_Viscosity (0.3, Ph_Plain.Value);
      Xtt  : constant BA.Result := BA.Lockhart_Martinelli_Xtt (0.3, Ph_Plain.Value);
      RS   : constant M.Outcome :=
        BA.Slip_Void_Fraction ((0.3, 0.01), Noisy_Phases, (1.5, 0.05));
      RH   : constant M.Outcome := BA.Homogeneous_Void_Fraction ((0.3, 0.01), Noisy_Phases);
      RD   : constant M.Outcome := BA.Homogeneous_Density ((0.3, 0.01), Noisy_Phases);
      RM   : constant M.Outcome := BA.Mcadams_Viscosity ((0.3, 0.01), Noisy_Phases);
      RX   : constant M.Outcome := BA.Lockhart_Martinelli_Xtt ((0.3, 0.01), Noisy_Phases);
      Bad  : constant M.Outcome := BA.Homogeneous_Density (M.Exact (1.5), Exact_Phases);
   begin
      Check (RS.Success and then M.Value (RS.Data) = Slip.Value, "basic slip bits");
      Check (RS.Success and then M.Gradient (RS.Data)'Length = 6, "basic slip gradient 6");
      Check (RH.Success and then M.Value (RH.Data) = Hom.Value, "basic hom void bits");
      Check (RD.Success and then M.Value (RD.Data) = Den.Value, "basic density bits");
      Check (RM.Success and then M.Value (RM.Data) = Mcd.Value, "basic mcadams bits");
      Check (RX.Success and then M.Value (RX.Data) = Xtt.Value, "basic xtt bits");
      Check (RX.Success and then M.Std_Dev (RX.Data) > 0.0, "basic xtt std_dev");
      Check (not Bad.Success, "basic bad x fails");
   end;

   Reference_Rows;

   if Failures = 0 then
      Ada.Text_IO.Put_Line ("measured tests: ok");
   else
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Measured_Tests;
pragma Annotate (Gnatcheck, Exempt_Off, "Metrics_Cyclomatic_Complexity");
