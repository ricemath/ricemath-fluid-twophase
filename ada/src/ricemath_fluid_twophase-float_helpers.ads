--  The float operations that src/ calls on the Float trait: abs, sqrt, cbrt, powf,
--  and the small helpers of the Go port (is_nan, is_finite, epsilon, fmin, fmax).
--  Math functions come from Ada.Numerics.Generic_Elementary_Functions, so a result
--  can differ from Rust in the last bits. Each fixture row has its own tolerance.
generic
   type Real is digits <>;
package Ricemath_Fluid_Twophase.Float_Helpers
  with SPARK_Mode => Off
is
   function Not_A_Number return Real;
   function Infinity return Real;
   function Is_NaN (X : Real) return Boolean;
   function Is_Finite (X : Real) return Boolean;
   function Epsilon return Real;
   function Abs_Value (X : Real) return Real;
   function Sqrt (X : Real) return Real;
   function Cbrt (X : Real) return Real;
   function Powf (X, P : Real) return Real;
   function Fmin (X, Other : Real) return Real;
   function Fmax (X, Other : Real) return Real;
end Ricemath_Fluid_Twophase.Float_Helpers;
