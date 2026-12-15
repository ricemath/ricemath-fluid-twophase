with Ada.Strings.Fixed;
with AUnit.Assertions, Fixture_Reader, Fixture_Replay;
with Ricemath_Fluid_Twophase.Flow;
with Ricemath_Fluid_Twophase.Friedel;
with Ricemath_Fluid_Twophase.Float_Helpers;
--  SPARK_Mode is Off: tests compare IEEE values with fixture bounds.
package body Part5_Tests with SPARK_Mode => Off is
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
      package F is new Flow (Real, P);
      package Fr is new Friedel (Real, P);
      package H is new Float_Helpers (Real);
      type Out_Result (Success : Boolean := True) is record
         Value : Real := 0.0;
         Fault : Error;
      end record;
      type Id is (Drift, Total, Gas, Liquid, Equilibrium, Slip_Q, Slip_R,
                  Friedel_M, Froude, Weber);
      Names : constant array (Id) of Text :=
        [To_Text ("drift_flux_quality"), To_Text ("total_superficial_velocity"),
         To_Text ("superficial_gas_velocity"), To_Text ("superficial_liquid_velocity"),
         To_Text ("equilibrium_quality"), To_Text ("slip_quality"),
         To_Text ("slip_ratio"), To_Text ("friedel_multiplier"),
         To_Text ("two_phase_froude_number"), To_Text ("two_phase_weber_number")];
      function Of_Flow (R : F.Result) return Out_Result
      is (if R.Success then (Success => True, Value => R.Value, Fault => <>)
          else (Success => False, Value => 0.0, Fault => R.Fault));
      function Of_Friedel (R : Fr.Result) return Out_Result
      is (if R.Success then (Success => True, Value => R.Value, Fault => <>)
          else (Success => False, Value => 0.0, Fault => R.Fault));
      function Call (K : Id; Args : String) return Out_Result is
         A : array (1 .. 12) of Real := [others => 1.0];
         First : Positive := Args'First;
         Last : Natural;
         Ph : P.Phases_Result;
         Start : constant Positive := (if K = Slip_R then 3 else 2);
      begin
         for I in 1 .. (case K is when Drift => 8, when Total .. Gas | Liquid | Slip_Q => 6,
                        when Equilibrium => 3, when Slip_R => 6,
                        when Friedel_M => 11, when Froude | Weber => 4) loop
            Last := Ada.Strings.Fixed.Index (Args, " ", First);
            if Last = 0 then
               Last := Args'Last + 1;
            end if;
            A (I) := Real (Num (Args (First .. Last - 1)));
            First := Last + 1;
         end loop;
         if K in Equilibrium | Froude | Weber then
            case K is
               when Equilibrium => return Of_Flow (F.Equilibrium_Quality (A (1), A (2), A (3)));
               when Froude => return Of_Friedel (Fr.Two_Phase_Froude_Number (A (1), A (2), A (3), A (4)));
               when others => return Of_Friedel (Fr.Two_Phase_Weber_Number (A (1), A (2), A (3), A (4)));
            end case;
         end if;
         Ph := P.New_Phases (A (Start), A (Start + 1), A (Start + 2), A (Start + 3));
         if not Ph.Success then
            return (Success => False, Value => 0.0, Fault => Ph.Fault);
         end if;
         case K is
            when Drift => return Of_Flow (F.Drift_Flux_Quality (A (1), Ph.Value, A (6), A (7), A (8)));
            when Total => return Of_Flow (F.Total_Superficial_Velocity (A (1), Ph.Value, A (6)));
            when Gas => return Of_Flow (F.Superficial_Gas_Velocity (A (1), Ph.Value, A (6)));
            when Liquid => return Of_Flow (F.Superficial_Liquid_Velocity (A (1), Ph.Value, A (6)));
            when Slip_Q => return Of_Flow (F.Slip_Quality (A (1), Ph.Value, A (6)));
            when Slip_R => return Of_Flow (F.Slip_Ratio (A (1), A (2), Ph.Value));
            when others => return Of_Friedel (Fr.Friedel_Multiplier
              (A (1), Ph.Value, A (6), A (7), A (8), A (9), A (10), A (11)));
         end case;
      end Call;
      --  Given the fixture files, when the ten functions run, then values and errors pass.
      procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Suffix : constant String := (if Real'Digits = Float'Digits then "_f32.tsv" else ".tsv");
         type Counts is array (Id) of Natural;
         Rows : Counts := [others => 0];
         State : Fixture_Replay.State;
      begin
         for File in 1 .. 2 loop
            declare
               Tab : constant Table := Read
                 ((if File = 1 then "tests/fixtures/values" else "tests/data/flow_2") & Suffix);
            begin
               for R in Tab.Rows.First_Index .. Tab.Rows.Last_Index loop
                  for K in Id loop
                     if Field (Tab, R, "function") = To_String (Names (K)) then
                        declare
                           Got : constant Out_Result := Call (K, Field (Tab, R, "args"));
                           Why : constant String :=
                             (if Got.Success then Fixture_Replay.Check_Value
                                (Tab, R, Long_Float (Got.Value), Long_Float (H.Epsilon), State)
                              else Fixture_Replay.Check_Error (Tab, R, Got.Fault));
                        begin
                           Rows (K) := Rows (K) + 1;
                           Assert (Why = "", To_String (Names (K)) & ": " & Why);
                        end;
                     end if;
                  end loop;
               end loop;
            end;
         end loop;
         Assert (Rows = [134, 26, 144, 144, 34, 81, 64, 585, 51, 51], "every fixture row replayed");
      end Replay;
      --  Given the Rust unit tests of the modules, when ported, then the same results hold.
      procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Ph : constant P.Phases :=
           P.New_Phases (958.35, 0.5975, 2.82e-4, 1.227e-5).Value;
         Mixed : constant Fr.Result := Fr.Friedel_Multiplier (0.0, Ph, 0.0589, 500.0, 0.05, 0.02, 0.025, 9.80665);
      begin
         Assert (Mixed.Success and then Mixed.Value = 1.0, "friedel x=0 is 1");
         Assert (Fr.Two_Phase_Froude_Number (4.0, 2.0, 1.0, 2.0).Value = 2.0, "Froude example");
         Assert (Fr.Two_Phase_Weber_Number (4.0, 2.0, 1.0, 2.0).Value = 4.0, "Weber example");
         Assert (To_String (Fr.Friedel_Multiplier (0.5, Ph, 0.0589, 500.0, 0.05, 0.02, 0.025, 0.0).Fault.Name) = "g",
                 "friedel names g");
         Assert (To_String (Fr.Two_Phase_Froude_Number (-1.0, 2.0, 1.0, 2.0).Fault.Name) = "mass_flux",
                 "Froude mass_flux first");
         Assert (F.Equilibrium_Quality (1.0, 0.0, 4.0).Value = 0.25, "equilibrium quality");
         Assert (To_String (F.Equilibrium_Quality (1.0, 4.0, 4.0).Fault.Name) = "h_gas",
                 "equilibrium order");
         Assert (F.Superficial_Gas_Velocity (0.0, Ph, 0.0).Value = 0.0, "zero velocity");
         Assert (To_String (F.Slip_Ratio (0.0, 0.5, Ph).Fault.Name) = "x", "slip_ratio open x");
         Assert (F.Drift_Flux_Quality (0.5, Ph, 100.0, 1.0, 0.0).Success, "drift valid");
         Assert (F.Drift_Flux_Quality (1.0, Ph, 100.0, 1.0e30, 0.0).Fault.Kind = No_Value
                 or else not F.Drift_Flux_Quality (1.0, Ph, 100.0, 1.0e30, 0.0).Success,
                 "drift no quality");
      end Properties;
   end Tests;
   package Small is new Tests (Float);
   package Wide is new Tests (Long_Float);
   overriding procedure Register_Tests (T : in out Part5_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Small.Replay'Access, "Flow and Friedel fixture replay: f32");
      Register_Routine (T, Wide.Replay'Access, "Flow and Friedel fixture replay: f64");
      Register_Routine (T, Small.Properties'Access, "Flow and Friedel properties: f32");
      Register_Routine (T, Wide.Properties'Access, "Flow and Friedel properties: f64");
   end Register_Tests;
   overriding function Name (T : Part5_Case) return AUnit.Message_String is
     (AUnit.Format ("Flow and Friedel"));
end Part5_Tests;
