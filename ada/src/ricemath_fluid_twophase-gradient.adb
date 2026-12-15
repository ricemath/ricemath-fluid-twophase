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
   is (Next
         (Next
            (Next
               (Validation.Positive_Value ("darcy_f", Darcy_F),
                Validation.Non_Negative ("mass_flux", Mass_Flux)),
             Next
               (Validation.Positive_Value ("diameter", Diameter),
                Validation.Positive_Value ("density", Density))),
          Validation.Finite_Value
            (Darcy_F * Mass_Flux * (Mass_Flux / Density) / (2.0 * Diameter))));

   function Muller_Steinhagen_Heck_Gradient
     (X, Dp_Liquid_Only, Dp_Gas_Only : Real) return Result
   is (Next
         (Next
            (Next
               (Validation.Fraction ("x", X),
                Validation.Non_Negative ("dp_liquid_only", Dp_Liquid_Only)),
             Validation.Non_Negative ("dp_gas_only", Dp_Gas_Only)),
          Validation.Finite_Value
            ((Dp_Liquid_Only + 2.0 * (Dp_Gas_Only - Dp_Liquid_Only) * X)
             * H.Cbrt (1.0 - X)
             + Dp_Gas_Only * (X * X * X))));

   function Gronnerud_Multiplier
     (X : Real; Ph : Properties.Phases; Mass_Flux, Diameter, G : Real)
      return Result
   is
      C : constant Result :=
        Next
          (Next
             (Next
                (Validation.Fraction ("x", X),
                 Validation.Positive_Value ("mass_flux", Mass_Flux)),
              Validation.Positive_Value ("diameter", Diameter)),
           Validation.Positive_Value ("g", G));
   begin
      if not C.Success then
         return C;
      end if;
      declare
         V      : constant Real := Mass_Flux / Ph.Rho_Liquid;
         Froude : constant Real := V * V / (G * Diameter);
         --  Rust takes the logarithm in f64, then rounds to the type.
         Ln     : constant Real :=
           (if Froude >= 1.0
            then 0.0
            else Real (HL.Ln (Long_Float (1.0 / Froude))));
         Factor : constant Real :=
           (if Froude >= 1.0
            then 1.0
            else H.Powf (Froude, Real (C_0_3)) + Real (C_0_0055) * Ln * Ln);
         Dp_Fr  : constant Real :=
           Factor
           * (X
              + 4.0
                * (H.Powf (X, Real (C_1_8))
                   - H.Powf (X, 10.0) * H.Sqrt (Factor)));
      begin
         return
           Validation.Finite_Value
             (1.0
              + Dp_Fr
                * ((Ph.Rho_Liquid / Ph.Rho_Gas)
                   / H.Powf (Ph.Mu_Liquid / Ph.Mu_Gas, Real (C_0_25))
                   - 1.0));
      end;
   end Gronnerud_Multiplier;

   function Gronnerud_Gradient
     (X                                      : Real;
      Ph                                     : Properties.Phases;
      Dp_Liquid_Only, Mass_Flux, Diameter, G : Real) return Result
   is
      C : constant Result :=
        Next
          (Validation.Fraction ("x", X),
           Validation.Non_Negative ("dp_liquid_only", Dp_Liquid_Only));
      M : constant Result :=
        (if C.Success
         then Gronnerud_Multiplier (X, Ph, Mass_Flux, Diameter, G)
         else C);
   begin
      return
        (if M.Success
         then Validation.Finite_Value (M.Value * Dp_Liquid_Only)
         else M);
   end Gronnerud_Gradient;
end Ricemath_Fluid_Twophase.Gradient;
