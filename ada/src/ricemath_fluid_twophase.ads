--  Two-phase flow correlations. Errors are values, not exceptions.

package Ricemath_Fluid_Twophase
  with SPARK_Mode => On
is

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
   function To_String (T : Text) return String
   with Post => To_String'Result'Length = T.Length;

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

   --  The public constants of src/ for one float type.
   --  SPARK_Mode is Off: float constants. Each value is built from the
   --  Long_Float constant, as Rust builds it from an f64.
   generic
      type Real is digits <>;
   package Constants with SPARK_Mode => Off is
      CHISHOLM_C_TT : constant Real :=
        Real (Ricemath_Fluid_Twophase.CHISHOLM_C_TT);
      CHISHOLM_C_VT : constant Real :=
        Real (Ricemath_Fluid_Twophase.CHISHOLM_C_VT);
      CHISHOLM_C_TV : constant Real :=
        Real (Ricemath_Fluid_Twophase.CHISHOLM_C_TV);
      CHISHOLM_C_VV : constant Real :=
        Real (Ricemath_Fluid_Twophase.CHISHOLM_C_VV);
      SMITH_K       : constant Real := Real (Ricemath_Fluid_Twophase.SMITH_K);
   end Constants;

   --  The densities and viscosities of a liquid and its gas phase
   --  (struct Phases of src/). SPARK_Mode is Off: float fields.
   generic
      type Real is digits <>;
   package Phases with SPARK_Mode => Off is
      type Phases is record
         Rho_Liquid : Real;
         Rho_Gas    : Real;
         Mu_Liquid  : Real;
         Mu_Gas     : Real;
      end record;
      type Phases_Result (Success : Boolean := True) is record
         case Success is
            when True =>
               Value : Phases;

            when False =>
               Fault : Error;
         end case;
      end record;
      --  Store densities (e.g. kg/m^3) and viscosities (e.g. Pa s) unchanged.
      --  Invalid_Input: nonfinite or nonpositive properties, in argument order,
      --  then rho_gas >= rho_liquid, then mu_gas > mu_liquid.
      function New_Phases
        (Rho_Liquid, Rho_Gas, Mu_Liquid, Mu_Gas : Real) return Phases_Result;
   end Phases;

end Ricemath_Fluid_Twophase;
