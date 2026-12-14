--  Two-phase flow correlations. Errors are values, not exceptions.
--  SPARK_Mode is Off here: the message builder uses 'Image.
package Ricemath_Fluid_Twophase with SPARK_Mode => Off is

   Version : constant String := "0.1.1";

   --  Public constants of src/. Generic users take Real (C64).
   CHISHOLM_C_TT : constant Long_Float := 20.0;
   CHISHOLM_C_VT : constant Long_Float := 12.0;
   CHISHOLM_C_TV : constant Long_Float := 10.0;
   CHISHOLM_C_VV : constant Long_Float := 5.0;
   SMITH_K       : constant Long_Float := 0.4;

   Max_Text : constant := 64;

   --  A short text of at most Max_Text characters.
   type Text is record
      Length : Natural range 0 .. Max_Text := 0;
      Data   : String (1 .. Max_Text) := [others => ' '];
   end record;

   function To_Text (S : String) return Text
     with Pre => S'Length <= Max_Text;
   function To_String (T : Text) return String;

   type Error_Kind is (Invalid_Input, No_Value, Length_Mismatch);

   --  One variant for each variant of the Rust Error and BatchError enums.
   type Error (Kind : Error_Kind := Invalid_Input) is record
      case Kind is
         when Invalid_Input =>
            Name   : Text;
            Reason : Text;
         when No_Value =>
            Why : Text;
         when Length_Mismatch =>
            Expected : Natural;
            Got      : Natural;
      end case;
   end record;

   function Invalid_Input_Error (Name, Reason : String) return Error
     with Pre => Name'Length <= Max_Text and Reason'Length <= Max_Text;
   function No_Value_Error (Reason : String) return Error
     with Pre => Reason'Length <= Max_Text;
   function Length_Mismatch_Error (Expected, Got : Natural) return Error;

   --  The Rust Display text of an error.
   function Message (E : Error) return String;

end Ricemath_Fluid_Twophase;
