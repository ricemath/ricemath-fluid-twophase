with Ada.Containers;
with Ada.Environment_Variables;
with Ada.Exceptions;
with Ada.Text_IO;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Fluid_Twophase.Float_Helpers;
package body Part2_Tests is
   use AUnit.Assertions;
   use Fixture_Reader;
   use type Ada.Containers.Count_Type;
   package H64 is new Ricemath_Fluid_Twophase.Float_Helpers (Long_Float);
   package H32 is new Ricemath_Fluid_Twophase.Float_Helpers (Float);
   function Raw_Rows (Path : String) return Natural is
      File  : Ada.Text_IO.File_Type;
      Count : Integer := -1;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Text : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Text'Length = 0 or else Text (Text'First) /= '#' then
               Count := Count + 1;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Count;
   end Raw_Rows;
   procedure Check_Rows (Name : String) is
   begin
      Assert (Natural (Read ("tests/fixtures/" & Name).Rows.Length)
              = Raw_Rows ("tests/fixtures/" & Name), "rows of " & Name);
      Assert (Read ("go/testdata/fixtures/" & Name).Rows.Length
              = Read ("tests/fixtures/" & Name).Rows.Length, "Go rows of " & Name);
   end Check_Rows;
   procedure Test_Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Check_Rows ("values.tsv");
      Check_Rows ("values_f32.tsv");
   end Test_Row_Counts;
   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Dir  : constant String :=
        (if Ada.Environment_Variables.Exists ("RICEMATH_ADA_OBJ")
         then Ada.Environment_Variables.Value ("RICEMATH_ADA_OBJ") else "target/ada");
      Path : constant String := Dir & "/bad_fixture.tsv";
      File : Ada.Text_IO.File_Type;
      Seen : Boolean := False;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (File, "# comment");
      Ada.Text_IO.Put_Line (File, "a" & ASCII.HT & "b");
      Ada.Text_IO.Put_Line (File, "1" & ASCII.HT & "2");
      Ada.Text_IO.Put_Line (File, "3");
      Ada.Text_IO.Close (File);
      begin
         declare
            Unused : constant Table := Read (Path);
         begin
            null;
         end;
      exception
         when E : Fixture_Error =>
            Seen := Ada.Exceptions.Exception_Message (E)
              = "fixture line 4: got 1 fields, want 2";
      end;
      Assert (Seen, "a bad row names its line");
   end Test_Bad_Row;
   procedure Test_Numbers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Seen : Boolean := False;
   begin
      Assert (Num ("-inf") < 0.0 and then Num ("inf") > Long_Float'Last, "infinities");
      Assert (H64.Is_NaN (Num ("nan")) and then Num ("2.5e-3") = 0.0025, "nan, decimal");
      begin
         Assert (Num ("x") = 0.0, "unreachable");
      exception
         when Fixture_Error =>
            Seen := True;
      end;
      Assert (Seen, "a bad number is an error");
   end Test_Numbers;
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab   : constant Table := Read ("tests/fixtures/values.tsv");
      S     : Fixture_Replay.State;
      Bad   : Natural := 0;
      Fails : Natural := 0;
   begin
      for R in Tab.Rows.First_Index .. Tab.Rows.Last_Index loop
         if Tab.Rows (R) (Col (Tab, "error")) = "-" then
            if Fixture_Replay.Check_Value
              (Tab, R, Num (Tab.Rows (R) (Col (Tab, "o"))), H64.Epsilon, S) /= ""
            then
               Bad := Bad + 1;
            end if;
            if Fixture_Replay.Check_Value (Tab, R, H64.Not_A_Number, H64.Epsilon, S) /= ""
            then
               Fails := Fails + 1;
            end if;
         end if;
      end loop;
      Assert (Bad = 0, "oracle values pass the replay" & Bad'Image);
      Assert (Fails > 0, "NaN fails the replay");
   end Test_Replay;
   procedure Test_Helpers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (H64.Epsilon = 2.0 ** (-52) and then H32.Epsilon = 2.0 ** (-23), "epsilon");
      Assert (H64.Sqrt (2.25) = 1.5 and then H64.Is_NaN (H64.Sqrt (-1.0)), "sqrt");
      Assert (H64.Cbrt (27.0) = 3.0 and then H64.Cbrt (-8.0) = -2.0, "cbrt cubes");
      Assert (abs (H64.Cbrt (2.0) - 1.2599210498948732) <= 6.0 * H64.Epsilon, "cbrt 2");
      Assert (H64.Powf (2.0, 10.0) = 1024.0 and then H64.Powf (-2.0, 3.0) = -8.0, "powf");
      Assert (H64.Is_NaN (H64.Powf (-2.0, 0.5)) and then H64.Powf (0.0, 0.0) = 1.0,
              "powf special");
      Assert (H64.Powf (0.0, -1.0) = H64.Infinity and then not H64.Is_Finite (H64.Infinity),
              "powf pole");
      Assert (H64.Fmin (H64.Not_A_Number, 2.0) = 2.0 and then H64.Fmax (1.0, 2.0) = 2.0,
              "fmin fmax");
      Assert (H32.Sqrt (2.25) = 1.5 and then H32.Cbrt (27.0) = 3.0, "Float");
   end Test_Helpers;
   overriding procedure Register_Tests (T : in out Part2_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Row_Counts'Access, "Fixture row counts equal the Go reader");
      Register_Routine (T, Test_Bad_Row'Access, "A bad row names the line");
      Register_Routine (T, Test_Numbers'Access, "Number fields");
      Register_Routine (T, Test_Replay'Access, "Replay helper rules");
      Register_Routine (T, Test_Helpers'Access, "Float helpers");
   end Register_Tests;
   overriding function Name (T : Part2_Case) return AUnit.Message_String is
     (AUnit.Format ("Fixture reader, replay and float helpers"));
end Part2_Tests;
