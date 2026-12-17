--  SPARK_Mode is Off: checks accept IEEE nonfinite inputs.

generic
   type Real is digits <>;
package Ricemath_Fluid_Twophase.Checks with SPARK_Mode => Off is
   type Result (Success : Boolean := True) is record
      case Success is
         when True =>
            Value : Real;

         when False =>
            Fault : Error;
      end case;
   end record;
   --  Finite positive input. Negative and zero inputs have distinct reasons.
   function Positive_Value (Name : String; X : Real) return Result;
   --  Finite input (check_finite of Rust).
   function Finite_Input (Name : String; X : Real) return Result;
   --  Finite input at least 0.
   function Non_Negative (Name : String; X : Real) return Result;
   --  Finite input in [Low, High] (check_between of Rust).
   function Between (Name : String; X, Low, High : Real) return Result;
   --  Fraction strictly inside (0, 1), after the closed check.
   function Open_Fraction (Name : String; X : Real) return Result;
   --  Dimensionless fraction in [0, 1]. Nonfinite inputs are checked first.
   function Fraction (Name : String; X : Real) return Result;
   --  A finite result, or No_Value with the Rust reason text.
   function Finite_Value (X : Real) return Result;
end Ricemath_Fluid_Twophase.Checks;
