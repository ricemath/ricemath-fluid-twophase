with Ada.Characters.Handling, Ada.Strings.Fixed;
with AUnit.Assertions, Fixture_Reader, Fixture_Replay;
with Ricemath_Fluid_Twophase.Gradient;
with Ricemath_Fluid_Twophase.Separated;
with Ricemath_Fluid_Twophase.Float_Helpers;
--  SPARK_Mode is Off: tests compare IEEE values with fixture bounds.
package body Part6_Tests with SPARK_Mode => Off is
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
      package G is new Gradient (Real, P);
      package S is new Separated (Real, P);
      package H is new Float_Helpers (Real);
      type Out_Result (Success : Boolean := True) is record
         Value : Real := 0.0;
         Fault : Error;
      end record;
      type Id is
        (Friction_Gradient, Muller_Steinhagen_Heck_Gradient, Void_Weighted_Density,
         Momentum_Density, Acceleration_Pressure_Change,
         Homogeneous_Acceleration_Pressure_Change, Hydrostatic_Gradient,
         Gas_Velocity, Liquid_Velocity, Gronnerud_Multiplier, Gronnerud_Gradient);
      function Of_G (R : G.Result) return Out_Result
      is (if R.Success then (Success => True, Value => R.Value, Fault => <>) else (Success => False, Value => 0.0, Fault => R.Fault));
      function Of_S (R : S.Result) return Out_Result
      is (if R.Success then (Success => True, Value => R.Value, Fault => <>) else (Success => False, Value => 0.0, Fault => R.Fault));
      function Call (K : Id; Args : String) return Out_Result is
         A : array (1 .. 13) of Real := [others => 1.0];
         First : Positive := Args'First;
         Last : Natural;
         N : constant Positive :=
           (case K is
              when Friction_Gradient => 4, when Muller_Steinhagen_Heck_Gradient => 3,
              when Void_Weighted_Density => 5, when Momentum_Density => 6,
              when Acceleration_Pressure_Change => 13,
              when Homogeneous_Acceleration_Pressure_Change => 11,
              when Hydrostatic_Gradient | Gas_Velocity | Liquid_Velocity => 7,
              when Gronnerud_Multiplier => 8, when Gronnerud_Gradient => 9);
         --  A Phases argument starts at index I (four numbers).
         function Ph (I : Positive) return P.Phases_Result
         is (P.New_Phases (A (I), A (I + 1), A (I + 2), A (I + 3)));
         P1 : constant Natural :=
           (case K is when Friction_Gradient | Muller_Steinhagen_Heck_Gradient => 0,
              when Void_Weighted_Density | Hydrostatic_Gradient | Gronnerud_Multiplier
                 | Gronnerud_Gradient => 2,
              when Acceleration_Pressure_Change => 4, when others => 3);
         P2 : constant Natural :=
           (case K is when Acceleration_Pressure_Change => 10,
              when Homogeneous_Acceleration_Pressure_Change => 8, when others => 0);
         R1, R2 : P.Phases_Result;
      begin
         for I in 1 .. N loop
            Last := Ada.Strings.Fixed.Index (Args & " ", " ", First);
            A (I) := Real (Num (Args (First .. Last - 1)));
            First := Last + 1;
         end loop;
         if P1 > 0 then
            R1 := Ph (P1);
            if not R1.Success then return (Success => False, Value => 0.0, Fault => R1.Fault); end if;
         end if;
         if P2 > 0 then
            R2 := Ph (P2);
            if not R2.Success then return (Success => False, Value => 0.0, Fault => R2.Fault); end if;
         end if;
         case K is
            when Friction_Gradient => return Of_G (G.Friction_Gradient (A (1), A (2), A (3), A (4)));
            when Muller_Steinhagen_Heck_Gradient => return Of_G (G.Muller_Steinhagen_Heck_Gradient (A (1), A (2), A (3)));
            when Void_Weighted_Density => return Of_S (S.Void_Weighted_Density (A (1), R1.Value));
            when Momentum_Density => return Of_S (S.Momentum_Density (A (1), A (2), R1.Value));
            when Acceleration_Pressure_Change =>
               return Of_S (S.Acceleration_Pressure_Change (A (1), A (2), A (3), R1.Value, A (8), A (9), R2.Value));
            when Homogeneous_Acceleration_Pressure_Change =>
               return Of_S (S.Homogeneous_Acceleration_Pressure_Change (A (1), A (2), R1.Value, A (7), R2.Value));
            when Hydrostatic_Gradient => return Of_S (S.Hydrostatic_Gradient (A (1), R1.Value, A (6), A (7)));
            when Gas_Velocity => return Of_S (S.Gas_Velocity (A (1), A (2), R1.Value, A (7)));
            when Liquid_Velocity => return Of_S (S.Liquid_Velocity (A (1), A (2), R1.Value, A (7)));
            when Gronnerud_Multiplier => return Of_G (G.Gronnerud_Multiplier (A (1), R1.Value, A (6), A (7), A (8)));
            when Gronnerud_Gradient => return Of_G (G.Gronnerud_Gradient (A (1), R1.Value, A (6), A (7), A (8), A (9)));
         end case;
      end Call;
      --  Given the fixture files, when the eleven functions run, then values and errors pass.
      procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Suffix : constant String := (if Real'Digits = Float'Digits then "_f32.tsv" else ".tsv");
         Rows : Natural := 0;
         State : Fixture_Replay.State;
      begin
         for File in 1 .. 3 loop
            declare
               Tab : constant Table := Read
                 ((case File is when 1 => "tests/fixtures/values", when 2 => "tests/data/acceleration",
                     when others => "tests/data/gronnerud") & Suffix);
            begin
               for R in Tab.Rows.First_Index .. Tab.Rows.Last_Index loop
                  for K in Id when Field (Tab, R, "function") = Ada.Characters.Handling.To_Lower (K'Image) loop
                     declare
                        Got : constant Out_Result := Call (K, Field (Tab, R, "args"));
                        Why : constant String :=
                          (if Got.Success
                           then Fixture_Replay.Check_Value (Tab, R, Long_Float (Got.Value), Long_Float (H.Epsilon), State)
                           else Fixture_Replay.Check_Error (Tab, R, Got.Fault));
                     begin
                        Rows := Rows + 1;
                        Assert (Why = "", Ada.Characters.Handling.To_Lower (K'Image) & ": " & Why);
                     end;
                  end loop;
               end loop;
            end;
         end loop;
         Assert (Rows = 921, "every fixture row replayed:" & Rows'Image);
      end Replay;
      --  Given the Rust unit tests of the modules, when ported, then the same results hold.
      procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Ph : constant P.Phases := P.New_Phases (1000.0, 1.0, 0.001, 0.00001).Value;
         function Name (R : G.Result) return String is (To_String (R.Fault.Name));
      begin
         Assert (G.Friction_Gradient (0.02, 1000.0, 0.02, 1000.0).Value = 500.0, "friction doc example");
         Assert (G.Muller_Steinhagen_Heck_Gradient (0.0, 100.0, 2000.0).Value = 100.0, "MSH x=0");
         Assert (G.Muller_Steinhagen_Heck_Gradient (1.0, 100.0, 2000.0).Value = 2000.0, "MSH x=1");
         Assert (G.Gronnerud_Multiplier (0.0, Ph, 300.0, 0.05, 9.81).Value = 1.0, "gronnerud x=0");
         Assert (G.Gronnerud_Gradient (0.0, Ph, 100.0, 300.0, 0.05, 9.81).Value = 100.0, "gronnerud gradient x=0");
         Assert (Name (G.Friction_Gradient (0.0, -1.0, 0.0, 0.0)) = "darcy_f"
           and Name (G.Friction_Gradient (0.02, -1.0, 0.0, 0.0)) = "mass_flux"
           and Name (G.Muller_Steinhagen_Heck_Gradient (0.5, 1.0, -1.0)) = "dp_gas_only"
           and Name (G.Gronnerud_Gradient (0.5, Ph, -1.0, 1.0, 1.0, 1.0)) = "dp_liquid_only", "gradient error names");
         Assert (S.Void_Weighted_Density (0.0, Ph).Value = 1000.0 and S.Void_Weighted_Density (1.0, Ph).Value = 1.0, "void weighted density ends");
         Assert (S.Hydrostatic_Gradient (0.0, Ph, 10.0, 1.0).Value = 10000.0, "hydrostatic");
         Assert (To_String (S.Momentum_Density (0.5, 1.0, Ph).Fault.Name) = "alpha"
           and To_String (S.Hydrostatic_Gradient (0.5, Ph, 10.0, 2.0).Fault.Name) = "sin_angle"
           and To_String (S.Acceleration_Pressure_Change (0.0, 0.1, 0.5, Ph, 0.2, 0.5, Ph).Fault.Name) = "mass_flux"
           and To_String (S.Gas_Velocity (0.5, 0.5, Ph, -1.0).Fault.Name) = "mass_flux", "separated error names");
      end Properties;
   end Tests;
   package Small is new Tests (Float);
   package Wide is new Tests (Long_Float);
   overriding procedure Register_Tests (T : in out Part6_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Small.Replay'Access, "Gradient and separated fixture replay: f32");
      Register_Routine (T, Wide.Replay'Access, "Gradient and separated fixture replay: f64");
      Register_Routine (T, Small.Properties'Access, "Gradient and separated properties: f32");
      Register_Routine (T, Wide.Properties'Access, "Gradient and separated properties: f64");
   end Register_Tests;
   overriding function Name (T : Part6_Case) return AUnit.Message_String is
     (AUnit.Format ("Gradient and separated"));
end Part6_Tests;
