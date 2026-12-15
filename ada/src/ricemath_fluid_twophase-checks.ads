--  SPARK_Mode is Off: checks accept IEEE nonfinite inputs.

generic
   type Real is digits <>;
package Ricemath_Fluid_Twophase.Checks with SPARK_Mode => Off is
   type Result (Success : Boolean := True) is record
      case Success is
         when True =>
            Value : Real := 0.0;

         when False =>
            Fault : Error;
      end case;
   end record;
   subtype Check_Result is Result;
   --  Finite positive input. Negative and zero inputs have distinct reasons.
   function Positive_Value (Name : String; X : Real) return Check_Result;
   --  Dimensionless fraction in [0, 1]. Nonfinite inputs are checked first.
   function Fraction (Name : String; X : Real) return Check_Result;
   --  A finite result, or No_Value with the Rust reason text.
   function Finite_Value (X : Real) return Result;
end Ricemath_Fluid_Twophase.Checks;
