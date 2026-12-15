--  The float operations that src/ calls on the Float trait: abs, sqrt, cbrt, powf,
--  and the small helpers of the Go port (is_nan, is_finite, epsilon, fmin, fmax).
--  Math functions come from Ada.Numerics.Generic_Elementary_Functions, so a result
--  can differ from Rust in the last bits. Each fixture row has its own tolerance.

generic
   type Real is digits <>;
package Ricemath_Fluid_Twophase.Float_Helpers
  with SPARK_Mode => Off
is
   --  SPARK_Mode is Off: float arithmetic and an instance of a math package.

   function Not_A_Number return Real;
   function Infinity return Real;

   function Is_NaN (X : Real) return Boolean;
   function Is_Finite (X : Real) return Boolean;

   --  The machine epsilon of Real, 2 ** (1 - digits).
   function Epsilon return Real;

   function Abs_Value (X : Real) return Real;

   --  A negative argument gives NaN, as in Rust.
   function Sqrt (X : Real) return Real;

   --  The cube root, with the sign of X.
   function Cbrt (X : Real) return Real;

   --  X to the power P, with the special cases of the C function pow.
   function Powf (X, P : Real) return Real;

   --  The comparisons select the second operand for NaN and equal values.
   function Fmin (X, Other : Real) return Real;
   function Fmax (X, Other : Real) return Real;

end Ricemath_Fluid_Twophase.Float_Helpers;
