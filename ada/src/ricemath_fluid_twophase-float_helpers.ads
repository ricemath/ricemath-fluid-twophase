--  Float operations of the Rust Float trait, on Ada.Numerics.Generic_Elementary_Functions.
--  Results can differ from Rust in the last bits; each fixture row has its tolerance.
--  SPARK_Mode is Off: IEEE floating-point arithmetic.

generic
   type Real is digits <>;
package Ricemath_Fluid_Twophase.Float_Helpers with SPARK_Mode => Off is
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
   function Fmin (X, Other : Real) return Real;
   function Fmax (X, Other : Real) return Real;
end Ricemath_Fluid_Twophase.Float_Helpers;
