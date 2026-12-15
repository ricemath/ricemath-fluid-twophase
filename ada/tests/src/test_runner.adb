with Ada.Command_Line;
with Ada.Text_IO;
with AUnit.Assertions;
with AUnit.Reporter.Text;
with AUnit.Run;
with AUnit.Test_Cases;
with AUnit.Test_Suites;
with Part2_Tests;
with Part3_Tests;
with Part4_Tests;
with Part5_Tests;
with Part6_Tests;
with Part7_Tests;
with Part8_Tests;
with Ricemath_Fluid_Twophase;

procedure Test_Runner is
   use AUnit.Assertions;
   use Ricemath_Fluid_Twophase;

   package K32 is new Ricemath_Fluid_Twophase.Constants (Float);
   package K64 is new Ricemath_Fluid_Twophase.Constants (Long_Float);
   package P64 is new Ricemath_Fluid_Twophase.Phases (Long_Float);

   package Cases is
      type Core_Case is new AUnit.Test_Cases.Test_Case with null record;
      overriding procedure Register_Tests (T : in out Core_Case);
      overriding function Name (T : Core_Case) return AUnit.Message_String;
   end Cases;

   package body Cases is
   --  The test runs from the repository root, as the gate does.
   procedure Test_Version (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      File  : Ada.Text_IO.File_Type;
      Want  : constant String := "version = """ & Version & """";
      Found : Boolean := False;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, "Cargo.toml");
      while not Ada.Text_IO.End_Of_File (File) loop
         if Ada.Text_IO.Get_Line (File) = Want then
            Found := True;
            exit;
         end if;
      end loop;
      Ada.Text_IO.Close (File);
      Assert (Found, "Version equals the version of Cargo.toml");
   end Test_Version;

   procedure Test_Error_Texts (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (Message (Invalid_Input_Error ("x", "must be finite"))
              = "invalid input x: must be finite", "InvalidInput text");
      Assert (Message (No_Value_Error ("quality is 0")) = "no value: quality is 0",
              "NoValue text");
      Assert (Message (Length_Mismatch_Error (3, 5))
              = "length mismatch: expected 3, got 5", "LengthMismatch text");
   end Test_Error_Texts;

   --  Opaque compare: stops the compiler from folding the test away.
   function Same (A, B : Long_Float) return Boolean is (A = B);
   pragma No_Inline (Same);

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
      Want  : constant array (1 .. 5) of Long_Float :=
        [20.0, 12.0, 10.0, 5.0, Ricemath_Fluid_Twophase.SMITH_K];
      Got64 : constant array (1 .. 5) of Long_Float :=
        [K64.CHISHOLM_C_TT, K64.CHISHOLM_C_VT, K64.CHISHOLM_C_TV,
         K64.CHISHOLM_C_VV, K64.SMITH_K];
      Got32 : constant array (1 .. 5) of Float :=
        [K32.CHISHOLM_C_TT, K32.CHISHOLM_C_VT, K32.CHISHOLM_C_TV,
         K32.CHISHOLM_C_VV, K32.SMITH_K];
   begin
      for I in Want'Range loop
         Assert (Same (Got64 (I), Want (I)), "Long_Float constant" & I'Image);
         Assert (Same (Long_Float (Got32 (I)), Long_Float (Float (Want (I)))),
                 "Float constant" & I'Image);
      end loop;
      Assert (Same (P64.Phases'(1.0, 2.0, 3.0, 4.0).Mu_Gas, 4.0), "Phases record");
   end Test_Constants;

   overriding procedure Register_Tests (T : in out Core_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Version'Unrestricted_Access, "Version equals Cargo.toml");
      Register_Routine (T, Test_Error_Texts'Unrestricted_Access, "Error texts equal Rust");
      Register_Routine (T, Test_Constants'Unrestricted_Access, "Constants equal Rust");
   end Register_Tests;

   overriding function Name (T : Core_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Fluid_Twophase");
   end Name;
   end Cases;

   --  Unrestricted_Access: the suite objects live in the main procedure.
   Result : aliased AUnit.Test_Suites.Test_Suite;
   Case_1 : aliased Cases.Core_Case;
   Case_2 : aliased Part2_Tests.Part2_Case;
   Case_3 : aliased Part3_Tests.Part3_Case;

   Case_4 : aliased Part4_Tests.Part4_Case;
   Case_5 : aliased Part5_Tests.Part5_Case;
   Case_6 : aliased Part6_Tests.Part6_Case;
   Case_7 : aliased Part7_Tests.Part7_Case;
   Case_8 : aliased Part8_Tests.Part8_Case;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
   begin
      AUnit.Test_Suites.Add_Test (Result'Unrestricted_Access, Case_1'Unrestricted_Access);
      AUnit.Test_Suites.Add_Test (Result'Unrestricted_Access, Case_2'Unrestricted_Access);
      AUnit.Test_Suites.Add_Test (Result'Unrestricted_Access, Case_3'Unrestricted_Access);
      AUnit.Test_Suites.Add_Test (Result'Unrestricted_Access, Case_4'Unrestricted_Access);
      AUnit.Test_Suites.Add_Test (Result'Unrestricted_Access, Case_5'Unrestricted_Access);
      AUnit.Test_Suites.Add_Test (Result'Unrestricted_Access, Case_6'Unrestricted_Access);
      AUnit.Test_Suites.Add_Test (Result'Unrestricted_Access, Case_7'Unrestricted_Access);
      AUnit.Test_Suites.Add_Test (Result'Unrestricted_Access, Case_8'Unrestricted_Access);
      return Result'Unrestricted_Access;
   end Suite;

   function Run is new AUnit.Run.Test_Runner_With_Status (Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
   use type AUnit.Status;
begin
   if Run (Reporter) = AUnit.Success then
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Success);
   else
      Ada.Command_Line.Set_Exit_Status (Ada.Command_Line.Failure);
   end if;
end Test_Runner;
