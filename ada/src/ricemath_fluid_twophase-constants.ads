--  The public constants of src/ for one float type.
--  SPARK_Mode is Off: float constants.
generic
   type Real is digits <>;
package Ricemath_Fluid_Twophase.Constants with SPARK_Mode => Off is

   --  Each value is built from the Long_Float constant, as Rust builds it from an f64.
   CHISHOLM_C_TT : constant Real := Real (Ricemath_Fluid_Twophase.CHISHOLM_C_TT);
   CHISHOLM_C_VT : constant Real := Real (Ricemath_Fluid_Twophase.CHISHOLM_C_VT);
   CHISHOLM_C_TV : constant Real := Real (Ricemath_Fluid_Twophase.CHISHOLM_C_TV);
   CHISHOLM_C_VV : constant Real := Real (Ricemath_Fluid_Twophase.CHISHOLM_C_VV);
   SMITH_K       : constant Real := Real (Ricemath_Fluid_Twophase.SMITH_K);

end Ricemath_Fluid_Twophase.Constants;
