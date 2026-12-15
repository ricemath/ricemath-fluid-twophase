with Ricemath_Fluid_Twophase.Float_Helpers;
--  SPARK_Mode is Off: IEEE floating-point arithmetic.

package body Ricemath_Fluid_Twophase.Gradient
  with SPARK_Mode => Off
is
   pragma Suppress (Validity_Check);
   pragma Suppress (Division_Check);
   package H is new Float_Helpers (Real);
   package HL is new Float_Helpers (Long_Float);

   C_0_3    : constant Long_Float := 0.3;
   C_0_0055 : constant Long_Float := 0.0055;
   C_1_8    : constant Long_Float := 1.8;
   C_0_25   : constant Long_Float := 0.25;

   --  Keep the first failure; else the next check.
   function Next (C, N : Result) return Result
   is (if C.Success then N else C);

   function Friction_Gradient
     (Darcy_F, Mass_Flux, Diameter, Density : Real) return Result
   is
      C : Result := Validation.Positive_Value ("darcy_f", Darcy_F);
   begin
      C := Next (C, Validation.Non_Negative ("mass_flux", Mass_Flux));
      C := Next (C, Validation.Positive_Value ("diameter", Diameter));
      C := Next (C, Validation.Positive_Value ("density", Density));
      if not C.Success then
         return C;
      end if;
      return
        Validation.Finite_Value
          (Darcy_F * Mass_Flux * (Mass_Flux / Density) / (2.0 * Diameter));
   end Friction_Gradient;

   function Muller_Steinhagen_Heck_Gradient
     (X, Dp_Liquid_Only, Dp_Gas_Only : Real) return Result
   is
      C : Result := Validation.Fraction ("x", X);
   begin
      C :=
        Next (C, Validation.Non_Negative ("dp_liquid_only", Dp_Liquid_Only));
      C := Next (C, Validation.Non_Negative ("dp_gas_only", Dp_Gas_Only));
      if not C.Success then
         return C;
      end if;
      return
        Validation.Finite_Value
          ((Dp_Liquid_Only + 2.0 * (Dp_Gas_Only - Dp_Liquid_Only) * X)
           * H.Cbrt (1.0 - X)
           + Dp_Gas_Only * (X * X * X));
   end Muller_Steinhagen_Heck_Gradient;

   function Gronnerud_Multiplier
     (X : Real; Ph : Properties.Phases; Mass_Flux, Diameter, G : Real)
      return Result
   is
      C                                                 : Result :=
        Validation.Fraction ("x", X);
      Velocity, Froude, Factor, Logarithm, Dp_Fr, Ratio : Real;
   begin
      C := Next (C, Validation.Positive_Value ("mass_flux", Mass_Flux));
      C := Next (C, Validation.Positive_Value ("diameter", Diameter));
      C := Next (C, Validation.Positive_Value ("g", G));
      if not C.Success then
         return C;
      end if;
      Velocity := Mass_Flux / Ph.Rho_Liquid;
      Froude := Velocity * Velocity / (G * Diameter);
      if Froude >= 1.0 then
         Factor := 1.0;
      else
         --  Rust takes the logarithm in f64, then rounds to the type.
         Logarithm := Real (HL.Ln (Long_Float (1.0 / Froude)));
         Factor :=
           H.Powf (Froude, Real (C_0_3))
           + Real (C_0_0055) * Logarithm * Logarithm;
      end if;
      Dp_Fr :=
        Factor
        * (X
           + 4.0
             * (H.Powf (X, Real (C_1_8))
                - H.Powf (X, 10.0) * H.Sqrt (Factor)));
      Ratio :=
        (Ph.Rho_Liquid / Ph.Rho_Gas)
        / H.Powf (Ph.Mu_Liquid / Ph.Mu_Gas, Real (C_0_25));
      return Validation.Finite_Value (1.0 + Dp_Fr * (Ratio - 1.0));
   end Gronnerud_Multiplier;

   function Gronnerud_Gradient
     (X                                      : Real;
      Ph                                     : Properties.Phases;
      Dp_Liquid_Only, Mass_Flux, Diameter, G : Real) return Result
   is
      C : Result := Validation.Fraction ("x", X);
   begin
      C :=
        Next (C, Validation.Non_Negative ("dp_liquid_only", Dp_Liquid_Only));
      if not C.Success then
         return C;
      end if;
      C := Gronnerud_Multiplier (X, Ph, Mass_Flux, Diameter, G);
      if not C.Success then
         return C;
      end if;
      return Validation.Finite_Value (C.Value * Dp_Liquid_Only);
   end Gronnerud_Gradient;
end Ricemath_Fluid_Twophase.Gradient;
