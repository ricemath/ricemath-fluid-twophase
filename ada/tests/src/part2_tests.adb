with Ada.Directories;
with Ada.Exceptions;
with Ada.Text_IO;
with Ada.Strings.Fixed;
with AUnit.Assertions;
with Fixture_Reader;
with Fixture_Replay;
with Ricemath_Fluid_Twophase.Float_Helpers;
--  SPARK_Mode is Off: tests exercise IEEE floating-point operations.
package body Part2_Tests with SPARK_Mode => Off is
   pragma Suppress (Validity_Check);
   use AUnit.Assertions;
   use Fixture_Reader;
   generic
      type Real is digits <>;
   procedure Helpers;
   procedure Helpers is
      package H is new Ricemath_Fluid_Twophase.Float_Helpers (Real);
      Nan : constant Real := H.Not_A_Number;
      Neg_Zero : constant Real := Real'Copy_Sign (0.0, -1.0);
   begin
      Assert (H.Epsilon = Real'Model_Epsilon and then H.Abs_Value (-2.5) = 2.5
        and then H.Sqrt (9.0) = 3.0 and then H.Cbrt (8.0) = 2.0
        and then H.Powf (2.0, 10.0) = 1024.0, "Go helper values");
      Assert (H.Is_NaN (Nan) and then not H.Is_NaN (1.0) and then H.Is_Finite (1.0)
        and then not H.Is_Finite (Nan) and then not H.Is_Finite (H.Infinity), "Go flags");
      Assert (H.Fmin (1.0, 2.0) = 1.0 and then H.Fmax (3.0, 2.0) = 3.0
        and then H.Fmin (Nan, 2.0) = 2.0 and then H.Fmax (Nan, 2.0) = 2.0
        and then H.Is_NaN (H.Fmin (2.0, Nan)) and then H.Is_NaN (H.Fmax (2.0, Nan)), "Go NaNs");
      Assert (Real'Copy_Sign (1.0, H.Fmin (0.0, Neg_Zero)) = -1.0
        and then Real'Copy_Sign (1.0, H.Fmax (0.0, Neg_Zero)) = -1.0
        and then Real'Copy_Sign (1.0, H.Abs_Value (Neg_Zero)) = 1.0, "Go signed zeros");
      Assert (H.Is_NaN (H.Sqrt (-1.0)) and then H.Is_NaN (H.Powf (-2.0, 0.5))
        and then H.Powf (0.0, 0.0) = 1.0 and then H.Powf (Neg_Zero, -3.0) = -H.Infinity
        and then H.Powf (-2.0, 3.0) = -8.0, "math domains and signs");
      Assert (H.Ln (1.0) = 0.0 and then H.Ln (0.0) = -H.Infinity
        and then H.Is_NaN (H.Ln (-1.0)) and then H.Sqrt (H.Infinity) = H.Infinity
        and then H.Cbrt (-H.Infinity) = -H.Infinity, "math endpoints");
      Assert (abs (H.Cbrt (2.0) - Real (Long_Float'(1.2599210498948732)))
        <= 6.0 * H.Epsilon and then H.Cbrt (-8.0) = -2.0, "cube roots");
      Assert (H.Powf (Real'Last, 2.0) = H.Infinity, "power overflow");
   end Helpers;
   --  Given Go inputs, when both precisions run, then helper results agree.
   procedure Test_Helpers (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      procedure Small is new Helpers (Float);
      procedure Wide is new Helpers (Long_Float);
   begin
      Small;
      Wide;
      Assert (Num ("-inf") < 0.0 and then Num ("inf") > Long_Float'Last
        and then Num ("nan") /= Num ("nan") and then Num ("2.5e-3") = 0.0025, "numbers");
   end Test_Helpers;
   --  Count noncomment lines independently using the Go reader's rule.
   function Go_Rows (Path : String) return Natural is
      File : Ada.Text_IO.File_Type;
      Count : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Line : constant String := Ada.Text_IO.Get_Line (File);
         begin
            if Line'Length = 0 or else Line (Line'First) /= '#' then
               Count := Count + 1;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      return Count - 1;
   end Go_Rows;
   --  Given every fixture, reading preserves Go counts; replay rejects wrong results.
   procedure Test_Fixtures (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      use Ada.Directories;
      use Ricemath_Fluid_Twophase;
      Search : Search_Type;
      Item : Directory_Entry_Type;
      package H is new Float_Helpers (Long_Float);
   begin
      Start_Search (Search, "tests/fixtures", "*.tsv");
      while More_Entries (Search) loop
         Get_Next_Entry (Search, Item);
         declare
            Tab : Table := Read (Full_Name (Item));
            S : Fixture_Replay.State;
            Eps : constant Long_Float := (if Simple_Name (Item) = "values_f32.tsv"
              then Long_Float (Float'Model_Epsilon) else H.Epsilon);
         begin
            Assert (Natural (Tab.Rows.Length) = Go_Rows (Full_Name (Item)), "Go row count");
            if Simple_Name (Item) in "values.tsv" | "values_f32.tsv" then
               for R in Tab.Rows.First_Index .. Tab.Rows.Last_Index loop
                  if Field (Tab, R, "error") = "-" then
                     Assert (Fixture_Replay.Check_Value
                       (Tab, R, Num (Field (Tab, R, "o")), Eps, S) = "", "oracle passes");
                     Assert (Fixture_Replay.Check_Value
                       (Tab, R, H.Not_A_Number, Eps, S) /= "", "NaN fails");
                  else
                     declare
                        Want : constant String := Field (Tab, R, "error");
                        Got : constant Error := (if Want = "NoValue" then No_Value_Error ("")
                          else Invalid_Input_Error (Want (Want'First + 13 .. Want'Last), ""));
                     begin
                        Assert (Fixture_Replay.Check_Error (Tab, R, Got) = "", "error matches");
                        Assert (Fixture_Replay.Check_Value (Tab, R, 0.0, Eps, S) /= "", "error row");
                     end;
                  end if;
               end loop;
               Assert (Fixture_Replay.Check_Value (Tab, 1, 1.0, Eps, S) /= "", "zero scale");
               S.Last.Clear;
               Assert (Fixture_Replay.Check_Value (Tab, 1, 0.0, Eps, S) = "", "start group");
               Tab.Rows (2).Replace_Element (Col (Tab, "mono"), "down");
               Assert (Ada.Strings.Fixed.Index (Fixture_Replay.Check_Value
                 (Tab, 2, Num (Field (Tab, 2, "o")), Eps, S), "route P") > 0, "reversed step");
            end if;
         end;
      end loop;
      End_Search (Search);
   end Test_Fixtures;
   --  Given a bad-width row, reading raises a diagnostic with its physical line.
   procedure Test_Bad_Row (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Path : constant String := "target/ada/bad_fixture.tsv";
      File : Ada.Text_IO.File_Type;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, Path);
      Ada.Text_IO.Put_Line (File, "# c" & ASCII.LF & "a" & ASCII.HT & "b" & ASCII.LF & "1" & ASCII.HT);
      Ada.Text_IO.Close (File);
      Assert (Field (Read (Path), 1, "b") = "", "empty field");
      Ada.Text_IO.Open (File, Ada.Text_IO.Append_File, Path);
      Ada.Text_IO.Put_Line (File, "3");
      Ada.Text_IO.Close (File);
      begin
         Assert (Read (Path).Rows.Is_Empty, "bad row accepted");
      exception
         when E : Fixture_Error =>
            Assert (Ada.Exceptions.Exception_Message (E)
              = "fixture line 4: got 1 fields, want 2", "bad row line");
      end;
   end Test_Bad_Row;
   overriding procedure Register_Tests (T : in out Part2_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Fixtures'Access, "Fixture counts and replay");
      Register_Routine (T, Test_Bad_Row'Access, "Bad row line");
      Register_Routine (T, Test_Helpers'Access, "Go helper inputs in both precisions");
   end Register_Tests;
   overriding function Name (T : Part2_Case) return AUnit.Message_String is
     (AUnit.Format ("Fixture reader, replay and float helpers"));
end Part2_Tests;
