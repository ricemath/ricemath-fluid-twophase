with Ricemath_Fluid_Twophase.Float_Helpers;
--  SPARK_Mode is Off: checks use IEEE floating-point comparisons.

package body Ricemath_Fluid_Twophase.Checks
  with SPARK_Mode => Off
is
   pragma Suppress (Validity_Check);
   package H is new Float_Helpers (Real);

   function Invalid (Name, Reason : String) return Result
   is (Success => False, Fault => Invalid_Input_Error (Name, Reason));

   function Positive_Value (Name : String; X : Real) return Result
   is (if not H.Is_Finite (X)
       then Invalid (Name, "must be finite")
       elsif X < 0.0
       then Invalid (Name, "must be at least 0")
       elsif X = 0.0
       then Invalid (Name, "must be greater than 0")
       else (Success => True, Value => X));

   function Fraction (Name : String; X : Real) return Result
   is (if not H.Is_Finite (X)
       then Invalid (Name, "must be finite")
       elsif X < 0.0 or else X > 1.0
       then Invalid (Name, "outside its interval")
       else (Success => True, Value => X));

   function Finite_Input (Name : String; X : Real) return Result
   is (if H.Is_Finite (X)
       then (Success => True, Value => X)
       else Invalid (Name, "must be finite"));

   function Non_Negative (Name : String; X : Real) return Result
   is (if not H.Is_Finite (X)
       then Invalid (Name, "must be finite")
       elsif X < 0.0
       then Invalid (Name, "must be at least 0")
       else (Success => True, Value => X));

   function Between (Name : String; X, Low, High : Real) return Result
   is (if not H.Is_Finite (X)
       then Invalid (Name, "must be finite")
       elsif X >= Low and then X <= High
       then (Success => True, Value => X)
       else Invalid (Name, "outside its interval"));

   function Open_Fraction (Name : String; X : Real) return Result
   is (if not H.Is_Finite (X)
       then Invalid (Name, "must be finite")
       elsif X < 0.0 or else X > 1.0
       then Invalid (Name, "outside its interval")
       elsif X <= 0.0 or else X >= 1.0
       then Invalid (Name, "must be greater than 0 and less than 1")
       else (Success => True, Value => X));

   function Finite_Value (X : Real) return Result
   is (if H.Is_Finite (X)
       then (Success => True, Value => X)
       else
         (Success => False,
          Fault   =>
            No_Value_Error ("the result is not a finite value of the type")));
end Ricemath_Fluid_Twophase.Checks;
