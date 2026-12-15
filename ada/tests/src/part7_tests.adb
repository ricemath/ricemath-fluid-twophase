with Ada.Characters.Handling, Ada.Strings.Fixed;
with AUnit.Assertions, Fixture_Reader, Fixture_Replay;
with Ricemath_Fluid_Twophase.Void_Drift;
with Ricemath_Fluid_Twophase.Void_Slip;
with Ricemath_Fluid_Twophase.Float_Helpers;
--  SPARK_Mode is Off: tests compare IEEE values with fixture bounds.
package body Part7_Tests with SPARK_Mode => Off is
   pragma Suppress (Validity_Check);
   use AUnit.Assertions;
   use Fixture_Reader;
   use Ricemath_Fluid_Twophase;
   generic
      type Real is digits <>;
   package Tests is
      procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class);
      procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class);
   end Tests;
   package body Tests is
      package P is new Phases (Real);
      package D is new Void_Drift (Real, P);
      package S is new Void_Slip (Real, P);
      package H is new Float_Helpers (Real);
      type Out_Result (Success : Boolean := True) is record Value : Real := 0.0; Fault : Error; end record;
      type Id is (Drift_Flux_Void_Fraction, Rouhani_Axelsson_Void_Fraction, Gregory_Scott_Void_Fraction,
                  Nicklin_Wilkes_Davidson_Void_Fraction, Dix_Void_Fraction, Rouhani_Axelsson_2_Void_Fraction,
                  Zivi_Void_Fraction, Chisholm_Void_Fraction, Smith_Void_Fraction, Armand_Void_Fraction,
                  Lockhart_Martinelli_Void_Fraction, Fauske_Void_Fraction, Huq_Loth_Void_Fraction, Baroczy_Void_Fraction);
      function Of_D (R : D.Result) return Out_Result
      is (if R.Success then (Success => True, Value => R.Value, Fault => <>) else (Success => False, Value => 0.0, Fault => R.Fault));
      function Of_S (R : S.Result) return Out_Result
      is (if R.Success then (Success => True, Value => R.Value, Fault => <>) else (Success => False, Value => 0.0, Fault => R.Fault));
      function Call (K : Id; Args : String) return Out_Result is
         A : array (1 .. 8) of Real := [others => 1.0];
         First : Positive := Args'First;  Last : Natural;
         N : constant Positive := (case K is when Drift_Flux_Void_Fraction | Rouhani_Axelsson_Void_Fraction | Dix_Void_Fraction | Nicklin_Wilkes_Davidson_Void_Fraction => 8,
            when Rouhani_Axelsson_2_Void_Fraction => 9, when others => 5);
         B : array (1 .. 9) of Real := [others => 1.0];
         R : P.Phases_Result;
      begin
         for I in 1 .. N loop
            Last := Ada.Strings.Fixed.Index (Args & " ", " ", First);
            B (I) := Real (Num (Args (First .. Last - 1)));
            First := Last + 1;
         end loop;
         A := [others => 1.0];
         R := P.New_Phases (B (2), B (3), B (4), B (5));
         if not R.Success then return (Success => False, Value => 0.0, Fault => R.Fault); end if;
         case K is
            when Drift_Flux_Void_Fraction => return Of_D (D.Drift_Flux_Void_Fraction (B (1), R.Value, B (6), B (7), B (8)));
            when Rouhani_Axelsson_Void_Fraction => return Of_D (D.Rouhani_Axelsson_Void_Fraction (B (1), R.Value, B (6), B (7), B (8)));
            when Gregory_Scott_Void_Fraction => return Of_D (D.Gregory_Scott_Void_Fraction (B (1), R.Value));
            when Nicklin_Wilkes_Davidson_Void_Fraction => return Of_D (D.Nicklin_Wilkes_Davidson_Void_Fraction (B (1), R.Value, B (6), B (7), B (8)));
            when Dix_Void_Fraction => return Of_D (D.Dix_Void_Fraction (B (1), R.Value, B (6), B (7), B (8)));
            when Rouhani_Axelsson_2_Void_Fraction => return Of_D (D.Rouhani_Axelsson_2_Void_Fraction (B (1), R.Value, B (6), B (7), B (8), B (9)));
            when Zivi_Void_Fraction => return Of_S (S.Zivi_Void_Fraction (B (1), R.Value));
            when Chisholm_Void_Fraction => return Of_S (S.Chisholm_Void_Fraction (B (1), R.Value));
            when Smith_Void_Fraction => return Of_S (S.Smith_Void_Fraction (B (1), R.Value));
            when Armand_Void_Fraction => return Of_S (S.Armand_Void_Fraction (B (1), R.Value));
            when Lockhart_Martinelli_Void_Fraction => return Of_S (S.Lockhart_Martinelli_Void_Fraction (B (1), R.Value));
            when Fauske_Void_Fraction => return Of_S (S.Fauske_Void_Fraction (B (1), R.Value));
            when Huq_Loth_Void_Fraction => return Of_S (S.Huq_Loth_Void_Fraction (B (1), R.Value));
            when Baroczy_Void_Fraction => return Of_S (S.Baroczy_Void_Fraction (B (1), R.Value));
         end case;
      end Call;
      --  Given the fixture files, when the fourteen functions run, then values and errors pass.
      procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Suffix : constant String := (if Real'Digits = Float'Digits then "_f32.tsv" else ".tsv");
         Rows : Natural := 0;  State : Fixture_Replay.State;
      begin
         for File in 1 .. 3 loop declare
               Tab : constant Table := Read ((case File is when 1 => "tests/fixtures/values", when 2 => "tests/data/drift_2", when others => "tests/data/void_slip_2") & Suffix);
            begin
               for R in Tab.Rows.First_Index .. Tab.Rows.Last_Index loop
                  for K in Id when Field (Tab, R, "function") = Ada.Characters.Handling.To_Lower (K'Image) loop
                     declare  Got : constant Out_Result := Call (K, Field (Tab, R, "args"));
                        Why : constant String := (if Got.Success then Fixture_Replay.Check_Value (Tab, R, Long_Float (Got.Value), Long_Float (H.Epsilon), State) else Fixture_Replay.Check_Error (Tab, R, Got.Fault));
                     begin
                        Rows := Rows + 1;
                        Assert (Why = "", Ada.Characters.Handling.To_Lower (K'Image) & ": " & Why);
                     end;
                  end loop;
               end loop;
            end;  end loop;
         Assert (Rows = 1162, "every fixture row replayed:" & Rows'Image);
      end Replay;
      --  Given the Rust unit tests of the modules, when ported, then the same results hold.
      procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Ph : constant P.Phases := P.New_Phases (1260.0, 20.2, 0.00024, 0.000011).Value;
         Prev : Real := D.Drift_Flux_Void_Fraction (0.3, Ph, 300.0, 1.0, 0.0).Value;
      begin
         for V of [Real (0.1), 0.5, 2.0] loop
            declare A : constant Real := D.Drift_Flux_Void_Fraction (0.3, Ph, 300.0, 1.0, V).Value;
            begin Assert (A < Prev, "drift velocity reduces void"); Prev := A; end;
         end loop;
         Assert (To_String (D.Drift_Flux_Void_Fraction (0.3, Ph, 300.0, 0.9, 0.0).Fault.Name) = "c0", "c0 error");
         Assert (To_String (D.Drift_Flux_Void_Fraction (0.3, Ph, 0.0, 0.9, -1.0).Fault.Name) = "mass_flux", "check order");
         Assert (To_String (D.Rouhani_Axelsson_Void_Fraction (0.3, Ph, 0.0, 0.0, 0.0).Fault.Name) = "sigma", "sigma first");
         Assert (S.Zivi_Void_Fraction (0.0, Ph).Value = 0.0, "zivi at x = 0");
         Assert (To_String (S.Smith_Void_Fraction (1.5, Ph).Fault.Name) = "x", "slip x error");
      end Properties;
   end Tests;
   package Small is new Tests (Float);
   package Wide is new Tests (Long_Float);
   overriding procedure Register_Tests (T : in out Part7_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Small.Replay'Access, "Void drift and slip fixture replay: f32");
      Register_Routine (T, Wide.Replay'Access, "Void drift and slip fixture replay: f64");
      Register_Routine (T, Small.Properties'Access, "Void drift and slip properties: f32");
      Register_Routine (T, Wide.Properties'Access, "Void drift and slip properties: f64");
   end Register_Tests;
   overriding function Name (T : Part7_Case) return AUnit.Message_String is
     (AUnit.Format ("Void drift and slip"));
end Part7_Tests;
