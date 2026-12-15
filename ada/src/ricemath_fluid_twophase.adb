with Ricemath_Fluid_Twophase.Checks;

package body Ricemath_Fluid_Twophase
  with SPARK_Mode => On
is

   function To_Text (S : String) return Text is
      Result : Text;
   begin
      Result.Length := S'Length;
      Result.Data (1 .. S'Length) := S;
      return Result;
   end To_Text;

   function To_String (T : Text) return String is
   begin
      return T.Data (1 .. T.Length);
   end To_String;

   function Invalid_Input_Error (Name, Reason : String) return Error is
   begin
      return
        (Kind   => Invalid_Input,
         Name   => To_Text (Name),
         Reason => To_Text (Reason));
   end Invalid_Input_Error;

   function No_Value_Error (Reason : String) return Error is
   begin
      return (Kind => No_Value, Why => To_Text (Reason));
   end No_Value_Error;

   function Length_Mismatch_Error (Expected, Got : Natural) return Error is
   begin
      return (Kind => Length_Mismatch, Expected => Expected, Got => Got);
   end Length_Mismatch_Error;

   function Img (N : Natural) return String
   with Post => Img'Result'Length <= Natural'Width
   is
      Raw : constant String := Natural'Image (N);
   begin
      return Raw (Raw'First + 1 .. Raw'Last);
   end Img;

   function Message (E : Error) return String is
   begin
      case E.Kind is
         when Invalid_Input   =>
            return
              "invalid input "
              & To_String (E.Name)
              & ": "
              & To_String (E.Reason);

         when No_Value        =>
            return "no value: " & To_String (E.Why);

         when Length_Mismatch =>
            return
              "length mismatch: expected "
              & Img (E.Expected)
              & ", got "
              & Img (E.Got);
      end case;
   end Message;

   --  SPARK_Mode is Off: validates floating-point properties.
   package body Phases
     with SPARK_Mode => Off
   is
      pragma Suppress (Validity_Check);
      package C is new Checks (Real);
      function New_Phases
        (Rho_Liquid, Rho_Gas, Mu_Liquid, Mu_Gas : Real) return Phases_Result
      is
         Values : constant array (1 .. 4) of Real :=
           [Rho_Liquid, Rho_Gas, Mu_Liquid, Mu_Gas];
         Names  : constant array (1 .. 4) of Text :=
           [To_Text ("rho_liquid"),
            To_Text ("rho_gas"),
            To_Text ("mu_liquid"),
            To_Text ("mu_gas")];
      begin
         for I in Values'Range loop
            declare
               Check : constant C.Check_Result :=
                 C.Positive_Value (To_String (Names (I)), Values (I));
            begin
               if not Check.Success then
                  return (Success => False, Fault => Check.Fault);
               end if;
            end;
         end loop;
         if Rho_Gas >= Rho_Liquid then
            return
              (Success => False,
               Fault   =>
                 Invalid_Input_Error
                   ("rho_gas", "must be less than rho_liquid"));
         elsif Mu_Gas > Mu_Liquid then
            return
              (Success => False,
               Fault   =>
                 Invalid_Input_Error ("mu_gas", "must be at most mu_liquid"));
         end if;
         return
           (Success => True,
            Value   => (Rho_Liquid, Rho_Gas, Mu_Liquid, Mu_Gas));
      end New_Phases;
   end Phases;
end Ricemath_Fluid_Twophase;
