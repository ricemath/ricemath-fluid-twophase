with Ada.Environment_Variables;
with Ada.Directories;
with Ada.Exceptions;
with Ada.Text_IO;
with Ada.Strings.Fixed;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Fluid_Twophase.Float_Helpers;
--  SPARK_Mode is Off: tests exercise floating-point operations.
package body Part2_Tests with SPARK_Mode => Off is
   --  These tests accept IEEE NaN and infinity as floating-point data.
   pragma Suppress (Validity_Check);
   use AUnit.Assertions;
   use Fixture_Reader;
   package H64 is new Ricemath_Fluid_Twophase.Float_Helpers (Long_Float);
   package H32 is new Ricemath_Fluid_Twophase.Float_Helpers (Float);
   --  Count physical data lines independently, as the Go reader does.
   function Go_Row_Count (Path : String) return Natural is
      File : Ada.Text_IO.File_Type;
      Lines : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length = 0 or else Line (Line'First) /= '#' then
               Lines := Lines + 1;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Lines - 1;
   end Go_Row_Count;
   --  Given every fixture, reading it preserves the Go row count and empty fields.
   procedure Test_Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Search : Ada.Directories.Search_Type;
      Entry_Info : Ada.Directories.Directory_Entry_Type;
   begin
      Ada.Directories.Start_Search (Search, "tests/fixtures", "*.tsv");
      while Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Entry_Info);
         declare
            Path : constant String := Ada.Directories.Full_Name (Entry_Info);
            Name : constant String := Ada.Directories.Simple_Name (Entry_Info);
            Tab : constant Table := Read (Path);
         begin
            Assert (Natural (Tab.Rows.Length) = Go_Row_Count (Path), "Go rows: " & Name);
            if Ada.Directories.Exists ("go/testdata/fixtures/" & Name) then
               Assert (Natural (Tab.Rows.Length)
                       = Go_Row_Count ("go/testdata/fixtures/" & Name), "Go copy: " & Name);
            end if;
         end;
      end loop;
      Ada.Directories.End_Search (Search);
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
      Ada.Text_IO.Put_Line (File, "# c" & ASCII.LF & "a" & ASCII.HT & "b" & ASCII.LF
                            & "1" & ASCII.HT);
      Ada.Text_IO.Close (File);
      declare
         Tab : constant Table := Read (Path);
      begin
         Assert (Tab.Rows (1) (Col (Tab, "b")) = "", "trailing empty field is kept");
      end;
      Ada.Text_IO.Open (File, Ada.Text_IO.Append_File, Path);
      Ada.Text_IO.Put_Line (File, "3");
      Ada.Text_IO.Close (File);
      begin
         Assert (Read (Path).Rows.Is_Empty, "unreachable");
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
   procedure Replay_File (Path : String; Eps : Long_Float) is
      use Ricemath_Fluid_Twophase;
      Tab : constant Table := Read (Path);
      S : Fixture_Replay.State;
      Count : Natural := 0;
   begin
      for R in Tab.Rows.First_Index .. Tab.Rows.Last_Index loop
         declare
            Expected : constant String := Tab.Rows (R) (Col (Tab, "error"));
         begin
            if Expected = "-" then
               Assert (Fixture_Replay.Check_Value
                 (Tab, R, Num (Tab.Rows (R) (Col (Tab, "o"))), Eps, S) = "",
                 "oracle passes line" & Positive'Image (Tab.Lines (R)));
               Assert (Fixture_Replay.Check_Value (Tab, R, H64.Not_A_Number, Eps, S) /= "",
                       "NaN fails");
            else
               declare
                  Got : constant Error :=
                    (if Expected = "NoValue" then No_Value_Error ("") else
                     Invalid_Input_Error (Expected (Expected'First + 13 .. Expected'Last), ""));
                  Wrong : constant Error :=
                    (if Expected = "NoValue" then Invalid_Input_Error ("", "") else
                     No_Value_Error (""));
               begin
                  Assert (Fixture_Replay.Check_Error (Tab, R, Got) = "", "expected error");
                  Assert (Fixture_Replay.Check_Error (Tab, R, Wrong) /= "", "wrong error");
                  Assert (Fixture_Replay.Check_Value (Tab, R, 0.0, Eps, S) /= "",
                          "value cannot replace error");
               end;
            end if;
            Count := Count + 1;
         end;
      end loop;
      Assert (Count > 0, "replay needs rows");
   end Replay_File;
   --  Given each precision, oracle rows pass and wrong values or errors fail.
   procedure Test_Replay (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Replay_File ("tests/fixtures/values.tsv", H64.Epsilon);
      Replay_File ("tests/fixtures/values_f32.tsv", Long_Float (H32.Epsilon));
   end Test_Replay;
   --  Given wrong finite values or a reversed step, replay reports the route.
   procedure Test_Replay_Guards (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tab : Table := Read ("tests/fixtures/values.tsv");
      S : Fixture_Replay.State;
      Fields : Field_Vectors.Vector := Tab.Rows (2);
      Y : constant Long_Float := Num (Fields (Col (Tab, "o")));
   begin
      Assert (Fixture_Replay.Check_Value (Tab, 1, 1.0, H64.Epsilon, S) /= "",
              "scale zero requires exact equality");
      Assert (Fixture_Replay.Check_Value (Tab, 2, Y * 2.0, H64.Epsilon, S) /= "",
              "wrong finite value fails O");
      Assert (Fixture_Replay.Check_Value (Tab, 1, 0.0, H64.Epsilon, S) = "",
              "start monotonic group");
      Fields.Replace_Element (Col (Tab, "mono"), "down");
      Tab.Rows.Replace_Element (2, Fields);
      Assert (Ada.Strings.Fixed.Index
              (Fixture_Replay.Check_Value (Tab, 2, Y, H64.Epsilon, S), "route P") > 0,
              "a reversed step fails P");
   end Test_Replay_Guards;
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
      Assert (H64.Powf (0.0, -1.0) = H64.Infinity, "powf pole");
      Assert (H64.Powf (-1.0, 9_000_000_000_000_001.0) = -1.0,
              "largest odd exponents keep the sign");
      Assert (H64.Fmin (H64.Not_A_Number, 2.0) = 2.0 and then H64.Fmax (1.0, 2.0) = 2.0,
              "fmin fmax");
      Assert (H32.Sqrt (2.25) = 1.5 and then H32.Cbrt (27.0) = 3.0, "Float");
      Assert (H64.Powf (Long_Float'Copy_Sign (0.0, -1.0), -3.0) = -H64.Infinity, "negative zero pole");
      Assert (H64.Ln (1.0) = 0.0 and then H64.Ln (0.0) = -H64.Infinity
              and then H64.Is_NaN (H64.Ln (-1.0)), "natural log domains");
      Assert (H64.Sqrt (H64.Infinity) = H64.Infinity
              and then H64.Ln (H64.Infinity) = H64.Infinity
              and then H64.Cbrt (-H64.Infinity) = -H64.Infinity, "infinite math");
      Assert (H64.Powf (Long_Float'Last, 2.0) = H64.Infinity, "power overflow");
      Assert (abs (H64.Cbrt (Long_Float'Last) / H64.Powf (Long_Float'Last, 1.0 / 3.0)
                   - 1.0) <= 128.0 * H64.Epsilon, "cube root at maximum");
   end Test_Helpers;
   --  Given the Go helper inputs, both Ada precisions give the same exact results.
   generic
      type Real is digits <>;
   procedure Go_Helper_Values;
   procedure Go_Helper_Values is
      package H is new Ricemath_Fluid_Twophase.Float_Helpers (Real);
      Nan : constant Real := H.Not_A_Number;
      Neg_Zero : constant Real := Real'Copy_Sign (0.0, -1.0);
   begin
      Assert (H.Abs_Value (-2.5) = 2.5 and then H.Sqrt (9.0) = 3.0
              and then H.Cbrt (8.0) = 2.0 and then H.Powf (2.0, 10.0) = 1024.0,
              "Go math wrapper inputs");
      Assert (H.Is_NaN (Nan) and then not H.Is_NaN (1.0)
              and then not H.Is_Finite (Nan) and then not H.Is_Finite (H.Infinity)
              and then H.Is_Finite (1.0), "Go flags");
      Assert (H.Fmin (1.0, 2.0) = 1.0 and then H.Fmax (3.0, 2.0) = 3.0
              and then H.Fmin (Nan, 2.0) = 2.0 and then H.Fmax (Nan, 2.0) = 2.0
              and then H.Is_NaN (H.Fmin (2.0, Nan))
              and then H.Is_NaN (H.Fmax (2.0, Nan)), "Go NaN selection");
      Assert (Real'Copy_Sign (1.0, H.Fmin (0.0, Neg_Zero)) = -1.0
              and then Real'Copy_Sign (1.0, H.Fmax (0.0, Neg_Zero)) = -1.0
              and then Real'Copy_Sign (1.0, H.Abs_Value (Neg_Zero)) = 1.0,
              "Go signed zeros");
   end Go_Helper_Values;
   procedure Test_Go_Inputs (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Small is new Go_Helper_Values (Float);
      procedure Wide is new Go_Helper_Values (Long_Float);
   begin
      Small;
      Wide;
   end Test_Go_Inputs;
   overriding procedure Register_Tests (T : in out Part2_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Row_Counts'Access, "Fixture row counts equal the Go reader");
      Register_Routine (T, Test_Bad_Row'Access, "A bad row names the line");
      Register_Routine (T, Test_Numbers'Access, "Number fields");
      Register_Routine (T, Test_Replay'Access, "Replay helper rules");
      Register_Routine (T, Test_Replay_Guards'Access, "Replay rejects wrong results");
      Register_Routine (T, Test_Helpers'Access, "Float helpers");
      Register_Routine (T, Test_Go_Inputs'Access, "Go helper values in both precisions");
   end Register_Tests;
   overriding function Name (T : Part2_Case) return AUnit.Message_String is
     (AUnit.Format ("Fixture reader, replay and float helpers"));
end Part2_Tests;
