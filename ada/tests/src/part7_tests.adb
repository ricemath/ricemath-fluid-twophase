with Ada.Characters.Handling, Ada.Strings.Fixed;
with AUnit.Assertions, Fixture_Reader, Fixture_Replay;
with Ricemath_Fluid_Twophase.Boiling_Condensation;
with Ricemath_Fluid_Twophase.Critical_Fittings;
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
      procedure Expansion (T : in out AUnit.Test_Cases.Test_Case'Class);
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
      type Real_Array is array (Positive range <>) of Real;
      package Bc is new Boiling_Condensation (Real);
      package Cf is new Critical_Fittings (Real);
      --  Given X39 fixtures, when each native Ada function runs, then Rust's bounds and errors hold.
      procedure Expansion (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Counts : array (1 .. 13) of Natural := [others => 0];
         Small : constant Boolean := Real'Digits = Float'Digits;
      begin
         for File in 1 .. 2 loop
            declare
               Tab : constant Table := Read
                 ("tests/fixtures/" & (if File = 1 then "boiling_condensation" else "critical_fittings")
                  & (if File = 1 and Small then "_f32.tsv" else ".tsv"));
            begin
               for Row in Tab.Rows.First_Index .. Tab.Rows.Last_Index loop
                  declare
                     Args : constant String := Field (Tab, Row, "args");
                     First : Positive := Args'First;
                     Last : Natural;
                     A : array (1 .. 8) of Real := [others => 0.0];
                     I : Positive := 1;
                     Got : Out_Result;
                     K : Natural := 0;
                     Name : constant String := Field (Tab, Row, "function");
                  begin
                     while First <= Args'Last loop
                        Last := Ada.Strings.Fixed.Index (Args & " ", " ", First);
                        A (I) := Real (Num (Args (First .. Last - 1)));
                        I := I + 1;
                        First := Last + 1;
                     end loop;
                     if Name = "thom_void_fraction" then
                        K := 1;
                        declare
                           R : constant Bc.Result := Bc.Thom_Void_Fraction (A (1), A (2));
                        begin
                           Got := (if R.Success then (Success => True, Value => R.Value, Fault => <>) else (False, 0.0, R.Fault));
                        end;
                     elsif Name = "thom_boiling_superheat" then
                        K := 2;
                        declare
                           R : constant Bc.Result := Bc.Thom_Boiling_Superheat (A (1), A (2));
                        begin
                           Got := (if R.Success then (Success => True, Value => R.Value, Fault => <>) else (False, 0.0, R.Fault));
                        end;
                     elsif Name = "cooper_pool_boiling_htc" then
                        K := 3;
                        declare
                           R : constant Bc.Result := Bc.Cooper_Pool_Boiling_Htc (A (1), A (2), A (3), A (4));
                        begin
                           Got := (if R.Success then (Success => True, Value => R.Value, Fault => <>) else (False, 0.0, R.Fault));
                        end;
                     elsif Name = "chen_enhancement_factor" then
                        K := 4;
                        declare
                           R : constant Bc.Result := Bc.Chen_Enhancement_Factor (A (1));
                        begin
                           Got := (if R.Success then (Success => True, Value => R.Value, Fault => <>) else (False, 0.0, R.Fault));
                        end;
                     elsif Name = "chen_suppression_factor" then
                        K := 5;
                        declare
                           R : constant Bc.Result := Bc.Chen_Suppression_Factor (A (1));
                        begin
                           Got := (if R.Success then (Success => True, Value => R.Value, Fault => <>) else (False, 0.0, R.Fault));
                        end;
                     elsif Name = "nusselt_vertical_condensation_htc" then
                        K := 6;
                        declare
                           R : constant Bc.Result := Bc.Nusselt_Vertical_Condensation_Htc (A (1), A (2), A (3), A (4), A (5), A (6), A (7), A (8));
                        begin
                           Got := (if R.Success then (Success => True, Value => R.Value, Fault => <>) else (False, 0.0, R.Fault));
                        end;
                     elsif Name = "shah_condensation_htc" then
                        K := 7;
                        declare
                           R : constant Bc.Result := Bc.Shah_Condensation_Htc (A (1), A (2), A (3));
                        begin
                           Got := (if R.Success then (Success => True, Value => R.Value, Fault => <>) else (False, 0.0, R.Fault));
                        end;
                     elsif Name = "critical_pressure_ratio_leung" then
                        K := 8;
                        declare
                           R : constant Cf.Result := Cf.Critical_Pressure_Ratio_Leung (A (1));
                        begin
                           Got := (if R.Success then (Success => True, Value => R.Value, Fault => <>) else (False, 0.0, R.Fault));
                        end;
                     elsif Name = "critical_mass_flux_leung" then
                        K := 9;
                        declare
                           R : constant Cf.Result := Cf.Critical_Mass_Flux_Leung (A (1), A (2), A (3));
                        begin
                           Got := (if R.Success then (Success => True, Value => R.Value, Fault => <>) else (False, 0.0, R.Fault));
                        end;
                     elsif Name = "critical_slip_ratio_fauske" then
                        K := 10;
                        declare
                           R : constant Cf.Result := Cf.Critical_Slip_Ratio_Fauske (A (1), A (2));
                        begin
                           Got := (if R.Success then (Success => True, Value => R.Value, Fault => <>) else (False, 0.0, R.Fault));
                        end;
                     elsif Name = "critical_slip_ratio_moody" then
                        K := 11;
                        declare
                           R : constant Cf.Result := Cf.Critical_Slip_Ratio_Moody (A (1), A (2));
                        begin
                           Got := (if R.Success then (Success => True, Value => R.Value, Fault => <>) else (False, 0.0, R.Fault));
                        end;
                     elsif Name = "fitting_multiplier_homogeneous" then
                        K := 12;
                        declare
                           R : constant Cf.Result := Cf.Fitting_Multiplier_Homogeneous (A (1), A (2), A (3));
                        begin
                           Got := (if R.Success then (Success => True, Value => R.Value, Fault => <>) else (False, 0.0, R.Fault));
                        end;
                     elsif Name = "fitting_multiplier_chisholm" then
                        K := 13;
                        declare
                           R : constant Cf.Result := Cf.Fitting_Multiplier_Chisholm (A (1), A (2), A (3), A (4));
                        begin
                           Got := (if R.Success then (Success => True, Value => R.Value, Fault => <>) else (False, 0.0, R.Fault));
                        end;
                     end if;
                     Assert (K /= 0, "every X39 fixture function is dispatched");
                     Counts (K) := Counts (K) + 1;
                     if not Got.Success then
                        Assert (Fixture_Replay.Check_Error (Tab, Row, Got.Fault) = "", Name & " error");
                     elsif File = 1 then
                        declare
                           Y : constant Long_Float := Long_Float (Got.Value);
                           O : constant Long_Float := Num (Field (Tab, Row, "o"));
                           Bound : constant Long_Float := Num (Field (Tab, Row, "k"))
                             * Long_Float (H.Epsilon) * Num (Field (Tab, Row, "scale"));
                        begin
                           Assert (Is_Absent (Field (Tab, Row, "error")), Name & " expected error");
                           Assert (abs (Y - O) <= Bound, Name & " route O boiling bound");
                           if not Is_Absent (Field (Tab, Row, "x")) then
                              declare
                                 Mirror : constant Long_Float := Num (Field (Tab, Row, "x"));
                              begin
                                 Assert (abs (Y - Mirror) <= Bound + abs (Mirror - O), Name & " route X boiling bound");
                              end;
                           end if;
                        end;
                     else
                        declare
                           O : constant Long_Float := Num (Field (Tab, Row, "o"));
                           Tol : constant Long_Float :=
                             (if Small then 32.0 * Long_Float (H.Epsilon)
                              elsif K <= 9 then 1.0E-12 else 1.0E-14);
                        begin
                           Assert (Is_Absent (Field (Tab, Row, "error")), Name & " expected error");
                           Assert (abs (Long_Float (Got.Value) - O) <= Tol * abs O, Name & " critical bound");
                        end;
                     end if;
                  end;
               end loop;
            end;
         end loop;
         for Count of Counts loop
            Assert (Count > 0, "all thirteen X39 functions replayed");
         end loop;
         --  Given boundary inputs, when evaluated, then limits, inverse forms and errors hold.
         Assert (Bc.Thom_Void_Fraction (0.0, 2.0).Value = 0.0, "Thom liquid limit");
         Assert (Bc.Thom_Void_Fraction (1.0, 2.0).Value = 1.0, "Thom gas limit");
         Assert (Bc.Thom_Boiling_Superheat (0.0, Real'Last).Value = 0.0, "zero heat flux");
         Assert (Bc.Chen_Enhancement_Factor (10.0).Value = 1.0, "Chen branch boundary");
         Assert (Bc.Chen_Suppression_Factor (0.0).Value = 1.0, "Chen zero Reynolds");
         Assert (Bc.Shah_Condensation_Htc (500.0, 0.0, 0.2).Value = 500.0, "Shah liquid limit");
         Assert (Bc.Shah_Condensation_Htc (500.0, 1.0, 0.2).Value = 0.0, "Shah gas limit");
         Assert (Cf.Critical_Slip_Ratio_Fauske (1.0, 1.0).Value = 1.0, "equal densities allowed");
         for X of Real_Array'(0.0, 0.25, 0.5, 1.0) loop
            Assert (abs (Cf.Fitting_Multiplier_Chisholm (X, 1000.0, 1.0, 1.0).Value
                    - Cf.Fitting_Multiplier_Homogeneous (X, 1000.0, 1.0).Value)
                    <= 4.0 * H.Epsilon * 1000.0, "b=1 is homogeneous");
         end loop;
         Assert (To_String (Bc.Thom_Void_Fraction (-1.0, -1.0).Fault.Name) = "x", "first invalid input");
         Assert (To_String (Bc.Cooper_Pool_Boiling_Htc (0.0, 1.0, 1.0, 1.0).Fault.Name) = "p_r", "open pressure");
         Assert (To_String (Cf.Critical_Mass_Flux_Leung (-1.0, -1.0, -1.0).Fault.Name) = "w", "omega first");
         Assert (To_String (Cf.Critical_Slip_Ratio_Moody (1.0, 2.0).Fault.Name) = "rho_gas", "density order");
         Assert (not Bc.Chen_Suppression_Factor (H.Infinity).Success, "infinite input");
         Assert (not Cf.Critical_Pressure_Ratio_Leung (H.Not_A_Number).Success, "NaN input");
      end Expansion;
      --  Given the Rust unit tests of the modules, when ported, then the same results hold.
      procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Ph : constant P.Phases := P.New_Phases (1260.0, 20.2, 0.00024, 0.000011).Value;
         Drift_Velocities : constant array (1 .. 3) of Real := [0.1, 0.5, 2.0];
         Prev : Real := D.Drift_Flux_Void_Fraction (0.3, Ph, 300.0, 1.0, 0.0).Value;
      begin
         for V of Drift_Velocities loop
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
      Register_Routine (T, Small.Expansion'Access, "X39 fixture replay: f32");
      Register_Routine (T, Wide.Expansion'Access, "X39 fixture replay: f64");
      Register_Routine (T, Small.Replay'Access, "Void drift and slip fixture replay: f32");
      Register_Routine (T, Wide.Replay'Access, "Void drift and slip fixture replay: f64");
      Register_Routine (T, Small.Properties'Access, "Void drift and slip properties: f32");
      Register_Routine (T, Wide.Properties'Access, "Void drift and slip properties: f64");
   end Register_Tests;
   overriding function Name (T : Part7_Case) return AUnit.Message_String is
     (AUnit.Format ("Void drift and slip"));
end Part7_Tests;
