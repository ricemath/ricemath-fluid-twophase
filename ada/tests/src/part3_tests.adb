with Ada.Strings.Fixed;
with AUnit.Assertions, Fixture_Reader, Fixture_Replay;
with Ricemath_Fluid_Twophase.Basic;
with Ricemath_Fluid_Twophase.Float_Helpers;
--  SPARK_Mode is Off: tests compare IEEE values and fixture tolerances.
package body Part3_Tests with SPARK_Mode => Off is
   pragma Suppress (Validity_Check);
   use AUnit.Assertions;
   use Fixture_Reader;
   use Ricemath_Fluid_Twophase;
   generic
      type Real is digits <>;
   package Tests is
      procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Errors (T : in out AUnit.Test_Cases.Test_Case'Class);
   end Tests;
   package body Tests is
      package P is new Phases (Real);
      package B is new Basic (Real, P);
      package H is new Float_Helpers (Real);
      type Function_Id is (Void_Fraction, Density, Viscosity, Xtt, Slip);
      Names : constant array (Function_Id) of Text :=
        [To_Text ("homogeneous_void_fraction"), To_Text ("homogeneous_density"),
         To_Text ("mcadams_viscosity"), To_Text ("lockhart_martinelli_xtt"),
         To_Text ("slip_void_fraction")];
      function Call (F : Function_Id; X : Real; Ph : P.Phases; S : Real := 1.0)
        return B.Result is
      begin
         case F is
            when Void_Fraction => return B.Homogeneous_Void_Fraction (X, Ph);
            when Density => return B.Homogeneous_Density (X, Ph);
            when Viscosity => return B.Mcadams_Viscosity (X, Ph);
            when Xtt => return B.Lockhart_Martinelli_Xtt (X, Ph);
            when Slip => return B.Slip_Void_Fraction (X, Ph, S);
         end case;
      end Call;
      --  Given both fixture types, when all basic rows run, then O/X/P and errors pass.
      procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Tab : constant Table := Read ("tests/fixtures/values"
           & (if Real'Digits = Float'Digits then "_f32" else "") & ".tsv");
         type Counts is array (Function_Id) of Natural;
         Rows, Bad : Counts := [others => 0];
         Want_Rows : constant Counts := [81, 81, 81, 81, 205];
         Want_Bad : constant Counts := [21, 21, 21, 25, 25];
         State : Fixture_Replay.State;
      begin
         for R in Tab.Rows.First_Index .. Tab.Rows.Last_Index loop
            for F in Function_Id loop
               if Field (Tab, R, "function") = To_String (Names (F)) then
                  declare
                     Args : constant String := Field (Tab, R, "args");
                     A : array (1 .. 6) of Real := [others => 1.0];
                     First : Positive := Args'First;
                     Last : Natural;
                  begin
                     for I in 1 .. (if F = Slip then 6 else 5) loop
                        Last := Ada.Strings.Fixed.Index (Args, " ", First);
                        if Last = 0 then
                           Last := Args'Last + 1;
                        end if;
                        A (I) := Real (Num (Args (First .. Last - 1)));
                        First := Last + 1;
                     end loop;
                     declare
                        Ph : constant P.Phases_Result := P.New_Phases (A (2), A (3), A (4), A (5));
                        Got : constant B.Result :=
                          (if Ph.Success then Call (F, A (1), Ph.Value, A (6))
                           else (Success => False, Fault => Ph.Fault));
                     begin
                        Rows (F) := Rows (F) + 1;
                        if Field (Tab, R, "error") /= "-" then
                           Bad (F) := Bad (F) + 1;
                        end if;
                        if Got.Success then
                           declare
                              Why : constant String := Fixture_Replay.Check_Value
                                (Tab, R, Long_Float (Got.Value), Long_Float (H.Epsilon), State);
                           begin
                              Assert (Why = "", To_String (Names (F)) & ": " & Why);
                           end;
                        else
                           declare
                              Why : constant String := Fixture_Replay.Check_Error (Tab, R, Got.Fault);
                           begin
                              Assert (Why = "", Why);
                           end;
                        end if;
                     end;
                  end;
               end if;
            end loop;
         end loop;
         Assert (Rows = Want_Rows and then Bad = Want_Bad, "all basic rows and error rows");
      end Replay;
      --  Given valid phases, when quality varies, then the Rust relations hold.
      procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Ph : constant P.Phases := P.New_Phases (958.35, 0.5975, 2.82e-4, 1.227e-5).Value;
         Samples : constant array (1 .. 5) of Real := [1.0e-6, 0.01, 0.3, 0.9, 0.999];
         Sweep : constant array (1 .. 6) of Real := [1.0e-9, 1.0e-3, 0.1, 0.5, 0.9, 1.0];
         Slip_Samples : constant array (1 .. 6) of Real := [0.0, 1.0e-6, 0.1, 0.5, 0.9, 1.0];
         Last : Real := Real'Last;
      begin
         for X of Samples loop
            declare
               Alpha : constant Real := B.Homogeneous_Void_Fraction (X, Ph).Value;
               Rho : constant Real := B.Homogeneous_Density (X, Ph).Value;
               Weighted : constant Real := Alpha * Ph.Rho_Gas + (1.0 - Alpha) * Ph.Rho_Liquid;
               S1 : constant Real := B.Slip_Void_Fraction (X, Ph, 1.5).Value;
               S2 : constant Real := B.Slip_Void_Fraction (X, Ph, 3.0).Value;
            begin
               Assert (abs (Weighted - Rho) <= 64.0 * H.Epsilon * Ph.Rho_Liquid,
                 "homogeneous density equals void-weighted density");
               Assert (S2 < S1 and then S1 < Alpha, "larger slip reduces void fraction");
            end;
         end loop;
         for X of Sweep loop
            declare
               Mu : constant Real := B.Mcadams_Viscosity (X, Ph).Value;
               V : constant Real := B.Lockhart_Martinelli_Xtt (X, Ph).Value;
            begin
               Assert (Mu >= Ph.Mu_Gas and then Mu <= Ph.Mu_Liquid, "viscosity bounds");
               Assert (V < Last, "Xtt falls with quality");
               Last := V;
            end;
         end loop;
         Assert (B.Homogeneous_Void_Fraction (0.0, Ph).Value = 0.0
           and then B.Homogeneous_Void_Fraction (1.0, Ph).Value = 1.0
           and then B.Mcadams_Viscosity (1.0, Ph).Value = Ph.Mu_Gas
           and then B.Lockhart_Martinelli_Xtt (1.0, Ph).Value = 0.0, "quality endpoints");
         declare
            Rho : constant Real := B.Homogeneous_Density (0.0, Ph).Value;
         begin
            Assert ((if Real'Digits = Long_Float'Digits then Rho = Ph.Rho_Liquid
                     else abs (Rho - Ph.Rho_Liquid) <= H.Epsilon * Ph.Rho_Liquid),
              "liquid density endpoint");
         end;
         Assert (Real'Copy_Sign (1.0, B.Homogeneous_Void_Fraction (0.0, Ph).Value) = 1.0
           and then Real'Copy_Sign (1.0, B.Lockhart_Martinelli_Xtt (1.0, Ph).Value) = 1.0,
           "endpoint zeros have the Rust sign");
         for X of Slip_Samples loop
            Assert (B.Slip_Void_Fraction (X, Ph, 1.0).Value
              = B.Homogeneous_Void_Fraction (X, Ph).Value
              and then Real'Copy_Sign (1.0, B.Slip_Void_Fraction (X, Ph, 1.0).Value)
                = Real'Copy_Sign (1.0, B.Homogeneous_Void_Fraction (X, Ph).Value),
              "slip one is homogeneous, including zero sign");
         end loop;
      end Properties;
      procedure Expect (Got : B.Result; Want : String) is
      begin
         Assert (not Got.Success and then Message (Got.Fault) = Want, Want);
      end Expect;
      --  Given invalid inputs, when checked, then the first error has the Rust text.
      procedure Errors (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Ph : constant P.Phases := P.New_Phases (1000.0, 1.0, 1.0e-3, 1.0e-5).Value;
      begin
         for F in Function_Id loop
            Expect (Call (F, H.Not_A_Number, Ph), "invalid input x: must be finite");
            Expect (Call (F, H.Infinity, Ph), "invalid input x: must be finite");
            Expect (Call (F, -0.1, Ph), "invalid input x: outside its interval");
            Expect (Call (F, 1.5, Ph), "invalid input x: outside its interval");
         end loop;
         Expect (B.Slip_Void_Fraction (H.Not_A_Number, Ph, 0.0),
           "invalid input x: must be finite");
         Expect (B.Slip_Void_Fraction (0.5, Ph, H.Infinity),
           "invalid input slip: must be finite");
         Expect (B.Slip_Void_Fraction (0.5, Ph, -1.0),
           "invalid input slip: must be at least 0");
         Expect (B.Slip_Void_Fraction (0.5, Ph, 0.0),
           "invalid input slip: must be greater than 0");
         Expect (B.Lockhart_Martinelli_Xtt (0.0, Ph),
           "no value: the result is not a finite value of the type");
         Assert (P.New_Phases (1000.0, 1.0, 1.0e-3, 1.0e-3).Success,
           "equal viscosities are valid");
         Assert (Message (P.New_Phases (H.Not_A_Number, 1.0, -1.0, 1.0e-5).Fault)
           = "invalid input rho_liquid: must be finite", "phase order");
         Assert (Message (P.New_Phases (1000.0, 1.0, 0.0, 1.0e-5).Fault)
           = "invalid input mu_liquid: must be greater than 0", "phase positive");
         Assert (Message (P.New_Phases (1000.0, 1000.0, 1.0e-3, 1.0e-5).Fault)
           = "invalid input rho_gas: must be less than rho_liquid", "density order");
         Assert (Message (P.New_Phases (1000.0, 1.0, 1.0e-3, 2.0e-3).Fault)
           = "invalid input mu_gas: must be at most mu_liquid", "viscosity order");
      end Errors;
   end Tests;
   package Small is new Tests (Float);
   package Wide is new Tests (Long_Float);
   --  Given f32 inputs, when Xtt runs in both types, then their values agree.
   procedure Agreement (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      package P32 is new Phases (Float);
      package P64 is new Phases (Long_Float);
      package B32 is new Basic (Float, P32);
      package B64 is new Basic (Long_Float, P64);
      Ph32 : constant P32.Phases := P32.New_Phases (1260.0, 20.2, 2.4e-4, 1.1e-5).Value;
      Ph64 : constant P64.Phases := P64.New_Phases
        (Long_Float (Ph32.Rho_Liquid), Long_Float (Ph32.Rho_Gas),
         Long_Float (Ph32.Mu_Liquid), Long_Float (Ph32.Mu_Gas)).Value;
      Samples : constant array (1 .. 4) of Float := [1.0e-6, 0.05, 0.5, 0.95];
   begin
      for X of Samples loop
         declare
            A : constant Float := B32.Lockhart_Martinelli_Xtt (X, Ph32).Value;
            B : constant Long_Float := B64.Lockhart_Martinelli_Xtt (Long_Float (X), Ph64).Value;
         begin
            Assert (abs (Long_Float (A) - B) <= 64.0 * Long_Float (Float'Model_Epsilon) * B,
              "f32 agrees with f64 at rounded inputs");
         end;
      end loop;
   end Agreement;
   overriding procedure Register_Tests (T : in out Part3_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Small.Replay'Access, "Basic fixture replay: f32");
      Register_Routine (T, Wide.Replay'Access, "Basic fixture replay: f64");
      Register_Routine (T, Small.Properties'Access, "Basic properties: f32");
      Register_Routine (T, Wide.Properties'Access, "Basic properties: f64");
      Register_Routine (T, Small.Errors'Access, "Basic errors: f32");
      Register_Routine (T, Wide.Errors'Access, "Basic errors: f64");
      Register_Routine (T, Agreement'Access, "Basic f32/f64 agreement");
   end Register_Tests;
   overriding function Name (T : Part3_Case) return AUnit.Message_String is
     (AUnit.Format ("Basic correlations"));
end Part3_Tests;
