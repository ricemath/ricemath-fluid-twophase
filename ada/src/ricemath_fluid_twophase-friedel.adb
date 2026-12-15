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

   function Friedel_Multiplier
     (X                                                        : Real;
      Ph                                                       :
        Properties.Phases;
      Sigma, Mass_Flux, Diameter, F_Liquid_Only, F_Gas_Only, G : Real)
      return Result
   is
      Check                  : Result := Validation.Fraction ("x", X);
      Names                  : constant array (1 .. 6) of Natural :=
        [1, 2, 3, 4, 5, 6];
      Rho                    : B.Result;
      W, R, E, F, Hh, Fr, We : Real;
   begin
      for I of Names loop
         exit when not Check.Success;
         case I is
            when 1      =>
               Check := Validation.Positive_Value ("sigma", Sigma);

            when 2      =>
               Check := Validation.Positive_Value ("mass_flux", Mass_Flux);

            when 3      =>
               Check := Validation.Positive_Value ("diameter", Diameter);

            when 4      =>
               Check :=
                 Validation.Positive_Value ("f_liquid_only", F_Liquid_Only);

            when 5      =>
               Check := Validation.Positive_Value ("f_gas_only", F_Gas_Only);

            when others =>
               Check := Validation.Positive_Value ("g", G);
         end case;
      end loop;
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
      Fr := Froude_Unchecked (Mass_Flux, Rho.Value, Diameter, G);
      We := Weber_Unchecked (Mass_Flux, Rho.Value, Diameter, Sigma);
      return
        Validation.Finite_Value
          (E
           + Real (3.24)
             * F
             * Hh
             / (H.Powf (Fr, Real (0.045)) * H.Powf (We, Real (0.035))));
   end Friedel_Multiplier;

   function Two_Phase_Froude_Number
     (Mass_Flux, Density, Diameter, G : Real) return Result
   is
      Check : Result := Validation.Non_Negative ("mass_flux", Mass_Flux);
   begin
      if Check.Success then
         Check := Validation.Positive_Value ("density", Density);
      end if;
      if Check.Success then
         Check := Validation.Positive_Value ("diameter", Diameter);
      end if;
      if Check.Success then
         Check := Validation.Positive_Value ("g", G);
      end if;
      return
        (if Check.Success
         then
           Validation.Finite_Value
             (Froude_Unchecked (Mass_Flux, Density, Diameter, G))
         else Check);
   end Two_Phase_Froude_Number;

   function Two_Phase_Weber_Number
     (Mass_Flux, Density, Diameter, Sigma : Real) return Result
   is
      Check : Result := Validation.Non_Negative ("mass_flux", Mass_Flux);
   begin
      if Check.Success then
         Check := Validation.Positive_Value ("density", Density);
      end if;
      if Check.Success then
         Check := Validation.Positive_Value ("diameter", Diameter);
      end if;
      if Check.Success then
         Check := Validation.Positive_Value ("sigma", Sigma);
      end if;
      return
        (if Check.Success
         then
           Validation.Finite_Value
             (Weber_Unchecked (Mass_Flux, Density, Diameter, Sigma))
         else Check);
   end Two_Phase_Weber_Number;
end Ricemath_Fluid_Twophase.Friedel;
