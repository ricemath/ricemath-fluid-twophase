with Ada.Text_IO;
with AUnit.Assertions;
with Ricemath_Fluid_Twophase;
with Ricemath_Fluid_Twophase.Constants;
with Ricemath_Fluid_Twophase.Phases;

package body Test_Cases is
   use AUnit.Assertions;
   use Ricemath_Fluid_Twophase;

   package K32 is new Ricemath_Fluid_Twophase.Constants (Float);
   package K64 is new Ricemath_Fluid_Twophase.Constants (Long_Float);
   package P64 is new Ricemath_Fluid_Twophase.Phases (Long_Float);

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

   procedure Test_Constants (T : in out AUnit.Test_Cases.Test_Case'Class) is
      pragma Unreferenced (T);
   begin
      Assert (K64.CHISHOLM_C_TT = 20.0 and K64.CHISHOLM_C_VT = 12.0
              and K64.CHISHOLM_C_TV = 10.0 and K64.CHISHOLM_C_VV = 5.0
              and K64.SMITH_K = 0.4, "Long_Float constants");
      Assert (K32.CHISHOLM_C_TT = 20.0 and K32.CHISHOLM_C_VT = 12.0
              and K32.CHISHOLM_C_TV = 10.0 and K32.CHISHOLM_C_VV = 5.0
              and K32.SMITH_K = Float (Long_Float'(0.4)), "Float constants");
      Assert (P64.Phases'(1.0, 2.0, 3.0, 4.0).Mu_Gas = 4.0, "Phases record");
   end Test_Constants;

   overriding procedure Register_Tests (T : in out Core_Case) is
      use AUnit.Test_Cases.Registration;
   begin
      Register_Routine (T, Test_Version'Access, "Version equals Cargo.toml");
      Register_Routine (T, Test_Error_Texts'Access, "Error texts equal Rust");
      Register_Routine (T, Test_Constants'Access, "Constants equal Rust");
   end Register_Tests;

   overriding function Name (T : Core_Case) return AUnit.Message_String is
      pragma Unreferenced (T);
   begin
      return AUnit.Format ("Ricemath_Fluid_Twophase");
   end Name;
end Test_Cases;
