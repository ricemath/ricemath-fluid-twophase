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

end Ricemath_Fluid_Twophase;
