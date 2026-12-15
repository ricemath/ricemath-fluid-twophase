with Ada.Numerics.Generic_Elementary_Functions;

package body Ricemath_Fluid_Twophase.Float_Helpers
  with SPARK_Mode => Off
is
   --  IEEE nonfinite values are valid inputs and outputs of these helpers.
   pragma Suppress (Validity_Check);
   pragma Suppress (Division_Check);
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Opaque (X : Real) return Real
   is (X);
   pragma No_Inline (Opaque);
   function Not_A_Number return Real is
      Zero : constant Real := Opaque (0.0);
   begin
      return Zero / Zero;
   end Not_A_Number;
   function Infinity return Real is
      Zero : constant Real := Opaque (0.0);
   begin
      return Opaque (1.0) / Zero;
   end Infinity;
   function Is_NaN (X : Real) return Boolean
   is (Opaque (X) /= Opaque (X));
   function Is_Finite (X : Real) return Boolean
   is (not Is_NaN (X) and then abs X <= Real'Last);
   function Epsilon return Real
   is (Real'Model_Epsilon);
   function Abs_Value (X : Real) return Real
   is (abs X);
   function Sqrt (X : Real) return Real is
   begin
      if Is_NaN (X) or else X < 0.0 then
         return Not_A_Number;
      end if;
      return Fn.Sqrt (X);
   end Sqrt;
   function Ln (X : Real) return Real is
   begin
      if Is_NaN (X) or else X < 0.0 then
         return Not_A_Number;
      elsif X = 0.0 then
         return -Infinity;
      end if;
      return Fn.Log (X);
   end Ln;
   function Cbrt (X : Real) return Real is
      A : constant Real := abs X;
      R : Real;
   begin
      if Is_NaN (X) or else X = 0.0 or else not Is_Finite (X) then
         return X;
      end if;
      R := Fn."**" (A, Real (Long_Float'(1.0 / 3.0)));
      --  Newton refinement avoids cubing a value near the range limits.
      R := (R + R + (A / R) / R) / 3.0;
      return (if X < 0.0 then -R else R);
   end Cbrt;
   function Is_Integer (P : Real) return Boolean
   is (Is_Finite (P) and then Real'Floor (P) = P);
   function Is_Odd (P : Real) return Boolean
   is (Is_Integer (P)
       and then abs P < 9.0E15
       and then Real'Remainder (P, 2.0) /= 0.0);
   function Powf (X, P : Real) return Real is
      A : constant Real := abs X;
      R : Real;
   begin
      if P = 0.0 or else X = 1.0 then
         return 1.0;
      elsif Is_NaN (X) or else Is_NaN (P) then
         return Not_A_Number;
      elsif A = 1.0 and then not Is_Finite (P) then
         return 1.0;
      elsif X = 0.0 then
         R := (if P < 0.0 then Infinity else 0.0);
         return
           (if Real'Copy_Sign (1.0, X) < 0.0 and then Is_Odd (P)
            then -R
            else R);
      elsif not Is_Finite (P) then
         return (if (A > 1.0) = (P > 0.0) then Infinity else 0.0);
      elsif not Is_Finite (X) then
         R := (if P > 0.0 then Infinity else 0.0);
      elsif X < 0.0 and then not Is_Integer (P) then
         return Not_A_Number;
      else
         begin
            R := Fn."**" (A, P);
         exception
            when Constraint_Error =>
               R := Infinity;
         end;
      end if;
      return (if X < 0.0 and then Is_Odd (P) then -R else R);
   end Powf;
   function Fmin (X, Other : Real) return Real
   is (if X < Other then X else Other);
   function Fmax (X, Other : Real) return Real
   is (if X > Other then X else Other);
end Ricemath_Fluid_Twophase.Float_Helpers;
