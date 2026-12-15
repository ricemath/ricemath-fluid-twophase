with Ada.Strings.Fixed;
with AUnit.Assertions, Fixture_Reader, Fixture_Replay;
with Ricemath_Fluid_Twophase.Chisholm;
with Ricemath_Fluid_Twophase.Float_Helpers;
--  SPARK_Mode is Off: tests compare IEEE values with fixture bounds.
package body Part4_Tests with SPARK_Mode => Off is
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
      package C is new Chisholm (Real);
      package H is new Float_Helpers (Real);
      type Id is (Martinelli, Liquid, Gas, Gradient, Coefficient, Multiplier, B_Gradient);
      Names : constant array (Id) of Text :=
        [To_Text ("martinelli_parameter"), To_Text ("chisholm_liquid_multiplier"),
         To_Text ("chisholm_gas_multiplier"), To_Text ("lockhart_martinelli_gradient"),
         To_Text ("chisholm_b_coefficient"), To_Text ("chisholm_b_multiplier"),
         To_Text ("chisholm_b_gradient")];
      function Call (F : Id; Args : String) return C.Result is
         A : array (1 .. 4) of Real;
         First : Positive := Args'First;
         Last : Natural;
      begin
         for I in 1 .. (case F is when Gradient => 3,
           when Multiplier | B_Gradient => 4, when others => 2) loop
            Last := Ada.Strings.Fixed.Index (Args, " ", First);
            if Last = 0 then
               Last := Args'Last + 1;
            end if;
            A (I) := Real (Num (Args (First .. Last - 1)));
            First := Last + 1;
         end loop;
         case F is
            when Martinelli => return C.Martinelli_Parameter (A (1), A (2));
            when Liquid => return C.Chisholm_Liquid_Multiplier (A (1), A (2));
            when Gas => return C.Chisholm_Gas_Multiplier (A (1), A (2));
            when Gradient => return C.Lockhart_Martinelli_Gradient (A (1), A (2), A (3));
            when Coefficient => return C.Chisholm_B_Coefficient (A (1), A (2));
            when Multiplier => return C.Chisholm_B_Multiplier (A (1), A (2), A (3), A (4));
            when B_Gradient => return C.Chisholm_B_Gradient (A (1), A (2), A (3), A (4));
         end case;
      end Call;
      --  Given both fixture files, when all seven functions run, then O/X/P and errors pass.
      procedure Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Suffix : constant String := (if Real'Digits = Float'Digits then "_f32.tsv" else ".tsv");
         type Counts is array (Id) of Natural;
         Rows, Bad : Counts := [others => 0];
         State : Fixture_Replay.State;
      begin
         for File in 1 .. 2 loop
            declare
               Tab : constant Table := Read
                 ((if File = 1 then "tests/fixtures/values" else "tests/data/chisholm_b") & Suffix);
            begin
               for R in Tab.Rows.First_Index .. Tab.Rows.Last_Index loop
                  for F in Id loop
                     if Field (Tab, R, "function") = To_String (Names (F)) then
                        declare
                           Got : constant C.Result := Call (F, Field (Tab, R, "args"));
                           Why : constant String :=
                             (if Got.Success then Fixture_Replay.Check_Value
                                (Tab, R, Long_Float (Got.Value), Long_Float (H.Epsilon), State)
                              else Fixture_Replay.Check_Error (Tab, R, Got.Fault));
                        begin
                           Rows (F) := Rows (F) + 1;
                           Bad (F) := Bad (F) + Boolean'Pos (Field (Tab, R, "error") /= "-");
                           Assert (Why = "", To_String (Names (F)) & ": " & Why);
                        end;
                     end if;
                  end loop;
               end loop;
            end;
         end loop;
         Assert (Rows = [35, 72, 76, 79, 23, 31, 31], "every fixture row replayed");
         Assert (Bad = (if Real'Digits = Float'Digits then [7, 12, 11, 9, 8, 16, 16]
                        else [7, 7, 6, 9, 8, 16, 16]), "every error row replayed");
      end Replay;
      --  Given valid gradients, when multipliers run, then the Rust algebra and limits hold.
      procedure Properties (T : in out AUnit.Test_Cases.Test_Case'Class) is
         pragma Unreferenced (T);
         Xs : constant array (1 .. 5) of Real := [1.0e-3, 0.1, 1.0, 7.0, 1.0e3];
         Cs : constant array (1 .. 3) of Real := [0.0, 5.0, 20.0];
         Gradients : constant array (1 .. 3, 1 .. 2) of Real :=
           [[100.0, 400.0], [1.0e-3, 1.0e4], [5.0, 5.0]];
         Gammas : constant array (1 .. 5) of Real := [2.0, 9.5, 10.0, 28.0, 60.0];
         Fluxes : constant array (1 .. 8) of Real :=
           [100.0, 500.0, 501.0, 600.0, 601.0, 1899.0, 1900.0, 5000.0];
         Qualities : constant array (1 .. 3) of Real := [0.0, 0.3, 1.0];
         Tiny : constant array (1 .. 2) of Real :=
           [Real'Model_Small, Real'Model_Small * H.Epsilon];
         G, Scaled, X, L, V, Previous : Real;
      begin
         for M of Xs loop
            for K of Cs loop
               G := C.Chisholm_Gas_Multiplier (M, K).Value;
               Scaled := M * M * C.Chisholm_Liquid_Multiplier (M, K).Value;
               Assert (abs (G - Scaled) <= 8.0 * H.Epsilon * abs G, "scaled multipliers");
            end loop;
         end loop;
         for I in Gradients'Range (1) loop
            L := Gradients (I, 1);
            G := Gradients (I, 2);
            X := C.Martinelli_Parameter (L, G).Value;
            V := C.Lockhart_Martinelli_Gradient (L, G, 20.0).Value;
            Scaled := L * C.Chisholm_Liquid_Multiplier (X, 20.0).Value;
            Assert (abs (V - Scaled) <= 16.0 * H.Epsilon * abs Scaled, "liquid gradient");
            Scaled := G * C.Chisholm_Gas_Multiplier (X, 20.0).Value;
            Assert (abs (V - Scaled) <= 16.0 * H.Epsilon * abs Scaled, "gas gradient");
         end loop;
         V := C.Lockhart_Martinelli_Gradient (1.0e30, 1.0e30, 20.0).Value;
         Assert (H.Is_Finite (V) and then abs (V - 2.2e31) <= 4.0 * H.Epsilon * 2.2e31,
           "gradient avoids product overflow");
         for Gamma of Gammas loop
            Previous := Real'Last;
            G := Gamma * Gamma;
            for Flux of Fluxes loop
               V := C.Chisholm_B_Coefficient (Gamma, Flux).Value;
               Assert (V <= Previous, "B decreases with flux");
               Previous := V;
               Assert (C.Chisholm_B_Multiplier (0.0, 1.0, G, Flux).Value = 1.0, "liquid limit");
               Assert (abs (C.Chisholm_B_Gradient (1.0, 1.0, G, Flux).Value - G)
                 <= 16.0 * H.Epsilon * G, "B gradient gas limit");
               for Q of Qualities loop
                  Assert (C.Chisholm_B_Multiplier (Q, G, G, Flux).Value = 1.0
                    and then C.Chisholm_B_Gradient (Q, G, G, Flux).Value = G, "equal gradients");
               end loop;
            end loop;
         end loop;
         Assert (To_String (C.Chisholm_Liquid_Multiplier (0.0, 20.0).Fault.Name) = "martinelli"
           and then To_String (C.Martinelli_Parameter (1.0, 0.0).Fault.Name) = "dp_gas",
           "invalid arguments named");
         Assert (To_String (C.Chisholm_B_Gradient (H.Not_A_Number, 0.0, 0.0, 0.0).Fault.Name) = "x"
           and then To_String (C.Chisholm_B_Multiplier (0.0, 0.0, 0.0, 0.0).Fault.Name)
             = "dp_liquid_only", "checks precede endpoint shortcuts");
         for Liquid_Only of Tiny loop
            Assert (C.Chisholm_B_Multiplier (1.0, Liquid_Only, Real'Last, 1.0).Fault.Kind
              = No_Value, "extreme gamma has no value");
         end loop;
      end Properties;
   end Tests;
   package Small is new Tests (Float);
   package Wide is new Tests (Long_Float);
   overriding procedure Register_Tests (T : in out Part4_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Small.Replay'Access, "Chisholm fixture replay: f32");
      Register_Routine (T, Wide.Replay'Access, "Chisholm fixture replay: f64");
      Register_Routine (T, Small.Properties'Access, "Chisholm properties: f32");
      Register_Routine (T, Wide.Properties'Access, "Chisholm properties: f64");
   end Register_Tests;
   overriding function Name (T : Part4_Case) return AUnit.Message_String is
     (AUnit.Format ("Chisholm correlations"));
end Part4_Tests;
