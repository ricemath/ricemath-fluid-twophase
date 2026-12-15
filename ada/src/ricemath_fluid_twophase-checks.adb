with Ricemath_Fluid_Twophase.Float_Helpers;
--  SPARK_Mode is Off: checks use IEEE floating-point comparisons.

package body Ricemath_Fluid_Twophase.Checks
  with SPARK_Mode => Off
is
   pragma Suppress (Validity_Check);
   package H is new Float_Helpers (Real);

   function Invalid (Name, Reason : String) return Result is
     (Success => False, Fault => Invalid_Input_Error (Name, Reason));

   function Positive_Value (Name : String; X : Real) return Check_Result is
   begin
      if not H.Is_Finite (X) then
         return Invalid (Name, "must be finite");
      elsif X < 0.0 then
         return Invalid (Name, "must be at least 0");
      elsif X = 0.0 then
         return Invalid (Name, "must be greater than 0");
      end if;
      return (Success => True, Value => 0.0);
   end Positive_Value;

   function Fraction (Name : String; X : Real) return Check_Result is
   begin
      if not H.Is_Finite (X) then
         return Invalid (Name, "must be finite");
      elsif X < 0.0 or else X > 1.0 then
         return Invalid (Name, "outside its interval");
      end if;
      return (Success => True, Value => 0.0);
   end Fraction;

   function Finite_Value (X : Real) return Result is
   begin
      if H.Is_Finite (X) then
         return (Success => True, Value => X);
      end if;
      return
        (Success => False,
         Fault   =>
           No_Value_Error ("the result is not a finite value of the type"));
   end Finite_Value;
end Ricemath_Fluid_Twophase.Checks;
