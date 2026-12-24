with Ada.Containers.Indefinite_Vectors;
with Ada.Directories;
with Ada.Strings.Fixed;
with Ada.Text_IO;
with AUnit.Assertions;
with Doc_Example;
--  SPARK_Mode is Off: tests read files and run the example program.
package body Part8_Tests with SPARK_Mode => Off is
   use AUnit.Assertions;

   package Line_Vectors is new Ada.Containers.Indefinite_Vectors (Positive, String);

   --  The tests run from the repository root, as the gate does.
   Doc_Path : constant String := "docs/ada.md";

   function Read_File (File : Ada.Text_IO.File_Type) return Line_Vectors.Vector is
      Lines : Line_Vectors.Vector;
   begin
      while not Ada.Text_IO.End_Of_File (File) loop
         Lines.Append (Ada.Text_IO.Get_Line (File));
      end loop;
      return Lines;
   end Read_File;

   function Read_Path (Path : String) return Line_Vectors.Vector is
      File  : Ada.Text_IO.File_Type;
      Lines : Line_Vectors.Vector;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      Lines := Read_File (File);
      Ada.Text_IO.Close (File);
      return Lines;
   end Read_Path;

   --  The lines of the fenced block that follows the marker line.
   function Block (Doc : Line_Vectors.Vector; Marker : String) return Line_Vectors.Vector is
      Lines : Line_Vectors.Vector;
      First : Natural := 0;
   begin
      for I in Doc.First_Index .. Doc.Last_Index loop
         if Doc (I) = Marker then
            First := I + 2;
            exit;
         end if;
      end loop;
      if First = 0 then
         return Lines;
      end if;
      for I in First .. Doc.Last_Index loop
         exit when Doc (I) = "```";
         Lines.Append (Doc (I));
      end loop;
      return Lines;
   end Block;

   --  Empty when the lines are equal. Else the text names the first line that differs.
   function First_Difference (Want, Got : Line_Vectors.Vector) return String is
      Count : constant Natural := Natural'Min (Natural (Want.Length), Natural (Got.Length));
   begin
      for I in 1 .. Count loop
         if Want (I) /= Got (I) then
            return "line" & I'Image & ": document has '" & Want (I) & "', program has '" & Got (I) & "'";
         end if;
      end loop;
      if Natural (Want.Length) /= Natural (Got.Length) then
         return "line" & Natural'Image (Count + 1) & ": the line counts differ";
      end if;
      return "";
   end First_Difference;

   procedure Test_Example_Code (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Diff : constant String :=
        First_Difference (Block (Read_Path (Doc_Path), "<!-- example: code -->"),
                          Read_Path ("ada/examples/doc_example.adb"));
   begin
      Assert (Diff = "", "example code equals the document: " & Diff);
   end Test_Example_Code;

   function Run_Example return Line_Vectors.Vector is
      File   : Ada.Text_IO.File_Type;
      Lines  : Line_Vectors.Vector;
      Screen : constant Ada.Text_IO.File_Access := Ada.Text_IO.Current_Output;
   begin
      Ada.Text_IO.Create (File, Ada.Text_IO.Out_File, "");
      Ada.Text_IO.Set_Output (File);
      Doc_Example;
      Ada.Text_IO.Set_Output (Screen.all);
      Ada.Text_IO.Reset (File, Ada.Text_IO.In_File);
      Lines := Read_File (File);
      Ada.Text_IO.Close (File);
      return Lines;
   end Run_Example;

   procedure Test_Example_Output (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Diff : constant String :=
        First_Difference (Block (Read_Path (Doc_Path), "<!-- example: output -->"), Run_Example);
   begin
      Assert (Diff = "", "example output equals the document: " & Diff);
   end Test_Example_Output;

   procedure Test_Changed_Line (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Doc     : constant Line_Vectors.Vector := Block (Read_Path (Doc_Path), "<!-- example: output -->");
      Changed : Line_Vectors.Vector := Doc;
   begin
      Assert (Natural (Doc.Length) >= 3, "the output block has lines");
      Changed.Replace_Element (3, Doc.Element (3) & " changed");
      declare
         Diff : constant String := First_Difference (Changed, Doc);
      begin
         Assert (Diff'Length > 8 and then Diff (Diff'First .. Diff'First + 7) = "line 3: ",
                 "a changed output line is found and named: " & Diff);
      end;
   end Test_Changed_Line;

   function Section_Text (Doc : Line_Vectors.Vector; Name : String) return String is
      Heading : constant String := "### `" & Name & "`";
      Found   : Boolean := False;
      Text    : String (1 .. 20_000);
      Last    : Natural := 0;
   begin
      for Line of Doc loop
         if Line = Heading then
            Found := True;
         elsif Found and then Line'Length > 2 and then Line (Line'First .. Line'First + 2) = "## " then
            exit;
         elsif Found and then Line'Length > 3 and then Line (Line'First .. Line'First + 3) = "### " then
            exit;
         elsif Found and then Last + Line'Length < Text'Last then
            Text (Last + 1 .. Last + Line'Length) := Line;
            Last := Last + Line'Length;
         end if;
      end loop;
      if not Found then
         return "";
      end if;
      return Text (1 .. Last) & "$";
   end Section_Text;

   procedure Check_Function (Doc : Line_Vectors.Vector; Name : String) is
      Text : constant String := Section_Text (Doc, Name);
      use Ada.Strings.Fixed;
   begin
      Assert (Text /= "", "docs/ada.md has a section for " & Name);
      Assert (Index (Text, "**Ada call:**") > 0, Name & " has the Ada call");
      Assert (Index (Text, "**Inputs, units and limits:**") > 0, Name & " has units and limits");
      Assert (Index (Text, "**Errors:**") > 0, Name & " has the errors");
      Assert (Index (Text, "**Example:**") > 0, Name & " has an example");
   end Check_Function;

   procedure Test_All_Functions (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Doc    : constant Line_Vectors.Vector := Read_Path (Doc_Path);
      Search : Ada.Directories.Search_Type;
      Item   : Ada.Directories.Directory_Entry_Type;
      Count  : Natural := 0;
      Overloads : Boolean := False;
      Prefix : constant String := "   function ";
   begin
      Check_Function (Doc, "New_Phases");
      Ada.Directories.Start_Search (Search, "ada/src", "ricemath_fluid_twophase-*.ads");
      while Ada.Directories.More_Entries (Search) loop
         Ada.Directories.Get_Next_Entry (Search, Item);
         declare
            File : constant String := Ada.Directories.Simple_Name (Item);
         begin
            if Ada.Strings.Fixed.Index (File, "-checks.") = 0
              and then Ada.Strings.Fixed.Index (File, "-float_helpers.") = 0
              and then Ada.Strings.Fixed.Index (File, "-measured.") = 0
            then
               Overloads := False;
               for Line of Read_Path (Ada.Directories.Full_Name (Item)) loop
                  --  Measured overloads share the plain names: count plain ones only.
                  if Ada.Strings.Fixed.Index (Line, "Measured overloads") > 0 then
                     Overloads := True;
                  end if;
                  if not Overloads
                    and then Line'Length > Prefix'Length
                    and then Line (Line'First .. Line'First + Prefix'Length - 1) = Prefix
                  then
                     declare
                        Rest : constant String := Line (Line'First + Prefix'Length .. Line'Last);
                        Stop : Natural := Rest'First;
                     begin
                        while Stop <= Rest'Last and then Rest (Stop) /= ' ' loop
                           Stop := Stop + 1;
                        end loop;
                        Check_Function (Doc, Rest (Rest'First .. Stop - 1));
                        Count := Count + 1;
                     end;
                  end if;
               end loop;
            end if;
         end;
      end loop;
      Ada.Directories.End_Search (Search);
      Assert (Count = 60, "60 public functions are in docs/ada.md, found" & Count'Image);
   end Test_All_Functions;

   overriding procedure Register_Tests (T : in out Part8_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Example_Code'Access, "Example code equals docs/ada.md");
      Register_Routine (T, Test_Example_Output'Access, "Example output equals docs/ada.md");
      Register_Routine (T, Test_Changed_Line'Access, "A changed output line is named");
      Register_Routine (T, Test_All_Functions'Access, "Every public function is in docs/ada.md");
   end Register_Tests;

   overriding function Name (T : Part8_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Part 8: user page and example");
   end Name;
end Part8_Tests;
