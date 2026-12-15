--  Math uses Ada elementary functions with fixture tolerances.
--  SPARK_Mode is Off: IEEE floating-point arithmetic.

generic
   type Real is digits <>;
package Ricemath_Fluid_Twophase.Float_Helpers with SPARK_Mode => Off is
   pragma Suppress (Validity_Check);
   function Not_A_Number return Real;
   function Infinity return Real;
   function Is_NaN (X : Real) return Boolean;
   function Is_Finite (X : Real) return Boolean;
   function Epsilon return Real
   is (Real'Model_Epsilon);
   function Abs_Value (X : Real) return Real
   is (abs X);
   function Sqrt (X : Real) return Real;
   function Ln (X : Real) return Real;
   function Cbrt (X : Real) return Real;
   function Powf (X, P : Real) return Real;
   function Fmin (X, Other : Real) return Real
   is (if X < Other then X else Other);
   function Fmax (X, Other : Real) return Real
   is (if X > Other then X else Other);
end Ricemath_Fluid_Twophase.Float_Helpers;
