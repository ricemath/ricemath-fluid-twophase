--  Measured overloads of Void_Slip against the C _propagate exports.
--  Build: ada/tests/measured/measured_tests.gpr (needs the capi static library).
with Ada.Command_Line;
with Ada.Text_IO;
with Ricemath_Fluid_Twophase;
with Ricemath_Fluid_Twophase.Basic;
with Ricemath_Fluid_Twophase.Measured;
with Ricemath_Fluid_Twophase.Void_Slip;

procedure Measured_Tests is
   package RFT renames Ricemath_Fluid_Twophase;
   package P64 is new RFT.Phases (Long_Float);
   package B64 is new RFT.Basic (Long_Float, P64);
   package V64 is new RFT.Void_Slip (Long_Float, P64);
   package M renames RFT.Measured;
   use type M.Note_Kind;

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

   if Failures = 0 then
      Ada.Text_IO.Put_Line ("measured tests: ok");
   else
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Measured_Tests;
