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

   package H64 is new Ricemath_Fluid_Twophase.Float_Helpers (Long_Float);
   package H32 is new Ricemath_Fluid_Twophase.Float_Helpers (Float);

   Value_Files : constant array (1 .. 3) of String (1 .. 21) :=
     ["values.tsv            ", "values_f32.tsv        ", "basic_derivatives.tsv "];

   function Trim (S : String) return String is
   begin
      for I in reverse S'Range loop
         if S (I) /= ' ' then
            return S (S'First .. I);
         end if;
      end loop;
      return "";
   end Trim;

   --  The rows counted by a plain line scan: not a comment line, not the header.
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

   procedure Test_Row_Counts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      for F of Value_Files loop
         Assert (Natural (Read ("tests/fixtures/" & Trim (F)).Rows.Length)
                 = Raw_Rows ("tests/fixtures/" & Trim (F)), "rows of " & Trim (F));
      end loop;
      --  The Go reader has the same rows of the two value files.
      for I in 1 .. 2 loop
         Assert (Read ("go/testdata/fixtures/" & Trim (Value_Files (I))).Rows.Length
                 = Read ("tests/fixtures/" & Trim (Value_Files (I))).Rows.Length,
                 "rows equal the Go rows of " & Trim (Value_Files (I)));
      end loop;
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
      Assert (H64.Is_NaN (Num ("nan")), "nan");
      Assert (Num ("2.5e-3") = 0.0025 and then Num ("0") = 0.0, "decimal text");
      Assert (Is_Absent ("-") and then not Is_Absent ("0"), "dash");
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
      Eps   : constant Long_Float := H64.Epsilon;
      Bad   : Natural := 0;
      Fails : Natural := 0;
   begin
      Assert (Eps = 2.0 ** (-52), "epsilon");
      --  The oracle value of a row always passes its own row.
      for R in Tab.Rows.First_Index .. Tab.Rows.Last_Index loop
         if Tab.Rows (R) (Col (Tab, "error")) = "-"
           and then Fixture_Replay.Check_Value
             (Tab, R, Num (Tab.Rows (R) (Col (Tab, "o"))), Eps, S) /= ""
         then
            Bad := Bad + 1;
         end if;
      end loop;
      Assert (Bad = 0, "oracle values pass the replay" & Bad'Image);
      --  NaN fails route O.
      for R in 1 .. 50 loop
         if Tab.Rows (R) (Col (Tab, "error")) = "-"
           and then Fixture_Replay.Check_Value (Tab, R, H64.Not_A_Number, Eps, S) /= ""
         then
            Fails := Fails + 1;
         end if;
      end loop;
      Assert (Fails > 0, "NaN fails the replay");
   end Test_Replay;

   procedure Test_Helpers_64 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Tol : constant Long_Float := 4.0 * H64.Epsilon;
   begin
      Assert (H64.Sqrt (2.25) = 1.5 and then H64.Sqrt (0.0) = 0.0, "sqrt");
      Assert (H64.Is_NaN (H64.Sqrt (-1.0)), "sqrt of a negative");
      Assert (H64.Cbrt (27.0) = 3.0 and then H64.Cbrt (-8.0) = -2.0, "cbrt exact cubes");
      Assert (abs (H64.Cbrt (2.0) - 1.2599210498948732) <= Tol * 1.26, "cbrt 2");
      Assert (H64.Cbrt (0.0) = 0.0 and then H64.Is_NaN (H64.Cbrt (H64.Not_A_Number)),
              "cbrt special");
      Assert (H64.Powf (2.0, 10.0) = 1024.0 and then H64.Powf (4.0, 0.5) = 2.0, "powf");
      Assert (H64.Powf (-2.0, 3.0) = -8.0 and then H64.Powf (-2.0, 2.0) = 4.0, "powf sign");
      Assert (H64.Is_NaN (H64.Powf (-2.0, 0.5)), "powf negative base");
      Assert (H64.Powf (0.0, 0.0) = 1.0 and then H64.Powf (0.0, 2.0) = 0.0, "powf zero");
      Assert (H64.Powf (0.0, -1.0) = H64.Infinity, "powf pole");
      Assert (H64.Abs_Value (-3.5) = 3.5, "abs");
      Assert (H64.Is_Finite (1.0) and then not H64.Is_Finite (H64.Infinity)
              and then not H64.Is_Finite (H64.Not_A_Number), "is_finite");
      Assert (H64.Fmin (1.0, 2.0) = 1.0 and then H64.Fmax (1.0, 2.0) = 2.0, "fmin fmax");
      Assert (H64.Fmin (H64.Not_A_Number, 2.0) = 2.0, "fmin selects the second for NaN");
   end Test_Helpers_64;

   procedure Test_Helpers_32 (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (H32.Epsilon = 2.0 ** (-23), "epsilon of Float");
      Assert (H32.Sqrt (2.25) = 1.5 and then H32.Cbrt (27.0) = 3.0, "sqrt and cbrt");
      Assert (H32.Powf (2.0, 10.0) = 1024.0, "powf");
      Assert (abs (H32.Cbrt (2.0) - 1.25992105) <= 4.0 * H32.Epsilon, "cbrt 2");
   end Test_Helpers_32;

   overriding procedure Register_Tests (T : in out Part2_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Row_Counts'Access, "Fixture row counts equal the Go reader");
      Register_Routine (T, Test_Bad_Row'Access, "A bad row names the line");
      Register_Routine (T, Test_Numbers'Access, "Number fields");
      Register_Routine (T, Test_Replay'Access, "Replay helper rules");
      Register_Routine (T, Test_Helpers_64'Access, "Float helpers, Long_Float");
      Register_Routine (T, Test_Helpers_32'Access, "Float helpers, Float");
   end Register_Tests;

   overriding function Name (T : Part2_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Fixture reader, replay and float helpers");
   end Name;

end Part2_Tests;
