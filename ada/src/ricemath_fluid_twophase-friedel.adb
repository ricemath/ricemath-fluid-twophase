with Ricemath_Fluid_Twophase.Basic;
with Ricemath_Fluid_Twophase.Float_Helpers;
--  SPARK_Mode is Off: correlations use IEEE floating-point arithmetic.

package body Ricemath_Fluid_Twophase.Friedel
  with SPARK_Mode => Off
is
   pragma Suppress (Validity_Check);
   pragma Suppress (Division_Check);
   package H is new Float_Helpers (Real);
   package B is new Basic (Real, Properties);

   function Froude_Unchecked
     (Mass_Flux, Density, Diameter, G : Real) return Real
   is
      V : constant Real := Mass_Flux / Density;
   begin
      return V * V / (G * Diameter);
   end Froude_Unchecked;

   function Weber_Unchecked
     (Mass_Flux, Density, Diameter, Sigma : Real) return Real
   is (Mass_Flux * (Mass_Flux / Density) * Diameter / Sigma);

   --  Keep the first failure; else check that V > 0.
   function Pos (C : Result; Name : String; V : Real) return Result
   is (if C.Success then Validation.Positive_Value (Name, V) else C);

   function Friedel_Multiplier
     (X                                                        : Real;
      Ph                                                       :
        Properties.Phases;
      Sigma, Mass_Flux, Diameter, F_Liquid_Only, F_Gas_Only, G : Real)
      return Result
   is
      Check          : Result := Validation.Fraction ("x", X);
      Rho            : B.Result;
      W, R, E, F, Hh : Real;
   begin
      Check := Pos (Check, "sigma", Sigma);
      Check := Pos (Check, "mass_flux", Mass_Flux);
      Check := Pos (Check, "diameter", Diameter);
      Check := Pos (Check, "f_liquid_only", F_Liquid_Only);
      Check := Pos (Check, "f_gas_only", F_Gas_Only);
      Check := Pos (Check, "g", G);
      if not Check.Success then
         return Check;
      end if;
      Rho := B.Homogeneous_Density (X, Ph);
      if not Rho.Success then
         return (Success => False, Fault => Rho.Fault);
      end if;
      W := 1.0 - X;
      R := Ph.Rho_Liquid / Ph.Rho_Gas;
      E := W * W + X * X * (R * (F_Gas_Only / F_Liquid_Only));
      F := H.Powf (X, Real (0.78)) * H.Powf (W, Real (0.224));
      Hh :=
        H.Powf (R, Real (0.91))
        * H.Powf (Ph.Mu_Gas / Ph.Mu_Liquid, Real (0.19))
        * H.Powf ((Ph.Mu_Liquid - Ph.Mu_Gas) / Ph.Mu_Liquid, Real (0.7));
      return
        Validation.Finite_Value
          (E
           + Real (3.24)
             * F
             * Hh
             / (H.Powf
                  (Froude_Unchecked (Mass_Flux, Rho.Value, Diameter, G),
                   Real (0.045))
                * H.Powf
                    (Weber_Unchecked (Mass_Flux, Rho.Value, Diameter, Sigma),
                     Real (0.035))));
   end Friedel_Multiplier;

   function Two_Phase_Froude_Number
     (Mass_Flux, Density, Diameter, G : Real) return Result
   is
      C : Result := Validation.Non_Negative ("mass_flux", Mass_Flux);
   begin
      C := Pos (C, "density", Density);
      C := Pos (C, "diameter", Diameter);
      C := Pos (C, "g", G);
      return
        (if C.Success
         then
           Validation.Finite_Value
             (Froude_Unchecked (Mass_Flux, Density, Diameter, G))
         else C);
   end Two_Phase_Froude_Number;

   function Two_Phase_Weber_Number
     (Mass_Flux, Density, Diameter, Sigma : Real) return Result
   is
      C : Result := Validation.Non_Negative ("mass_flux", Mass_Flux);
   begin
      C := Pos (C, "density", Density);
      C := Pos (C, "diameter", Diameter);
      C := Pos (C, "sigma", Sigma);
      return
        (if C.Success
         then
           Validation.Finite_Value
             (Weber_Unchecked (Mass_Flux, Density, Diameter, Sigma))
         else C);
   end Two_Phase_Weber_Number;
end Ricemath_Fluid_Twophase.Friedel;
