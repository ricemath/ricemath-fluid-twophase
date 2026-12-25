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
      Check                  : Result := Validation.Fraction ("x", X);
      Rho                    : B.Result;
      W, R, E, F, Hh, Fr, We : Real;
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

   --  Measured overloads: the C exports of the capi crate, through Measured.
   Mn_x                     : aliased constant String := "x";
   Mn_rho_liquid            : aliased constant String := "rho_liquid";
   Mn_rho_gas               : aliased constant String := "rho_gas";
   Mn_mu_liquid             : aliased constant String := "mu_liquid";
   Mn_mu_gas                : aliased constant String := "mu_gas";
   Mn_sigma                 : aliased constant String := "sigma";
   Mn_mass_flux             : aliased constant String := "mass_flux";
   Mn_diameter              : aliased constant String := "diameter";
   Mn_f_liquid_only         : aliased constant String := "f_liquid_only";
   Mn_f_gas_only            : aliased constant String := "f_gas_only";
   Mn_g                     : aliased constant String := "g";
   Names_Friedel_Multiplier : constant M.Name_List :=
     [Mn_x'Unchecked_Access,
      Mn_rho_liquid'Unchecked_Access,
      Mn_rho_gas'Unchecked_Access,
      Mn_mu_liquid'Unchecked_Access,
      Mn_mu_gas'Unchecked_Access,
      Mn_sigma'Unchecked_Access,
      Mn_mass_flux'Unchecked_Access,
      Mn_diameter'Unchecked_Access,
      Mn_f_liquid_only'Unchecked_Access,
      Mn_f_gas_only'Unchecked_Access,
      Mn_g'Unchecked_Access];

   function Friedel_Multiplier
     (X             : M.Measured;
      Ph            : Measured_Phases;
      Sigma         : M.Measured;
      Mass_Flux     : M.Measured;
      Diameter      : M.Measured;
      F_Liquid_Only : M.Measured;
      F_Gas_Only    : M.Measured;
      G             : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Friedel_Multiplier,
          [X,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           Sigma,
           Mass_Flux,
           Diameter,
           F_Liquid_Only,
           F_Gas_Only,
           G],
          M.No_Correlation,
          Names_Friedel_Multiplier));
   function Friedel_Multiplier
     (X             : M.Measured;
      Ph            : Measured_Phases;
      Sigma         : M.Measured;
      Mass_Flux     : M.Measured;
      Diameter      : M.Measured;
      F_Liquid_Only : M.Measured;
      F_Gas_Only    : M.Measured;
      G             : M.Measured;
      Correlation   : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Friedel_Multiplier,
          [X,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           Sigma,
           Mass_Flux,
           Diameter,
           F_Liquid_Only,
           F_Gas_Only,
           G],
          Correlation,
          Names_Friedel_Multiplier));
   Mn_density : aliased constant String := "density";
   Names_Two_Phase_Froude_Number : constant M.Name_List :=
     [Mn_mass_flux'Unchecked_Access,
      Mn_density'Unchecked_Access,
      Mn_diameter'Unchecked_Access,
      Mn_g'Unchecked_Access];
   Names_Two_Phase_Weber_Number : constant M.Name_List :=
     [Mn_mass_flux'Unchecked_Access,
      Mn_density'Unchecked_Access,
      Mn_diameter'Unchecked_Access,
      Mn_sigma'Unchecked_Access];

   function Two_Phase_Froude_Number
     (Mass_Flux : M.Measured;
      Density   : M.Measured;
      Diameter  : M.Measured;
      G         : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Two_Phase_Froude_Number,
          [Mass_Flux,
           Density,
           Diameter,
           G],
          M.No_Correlation,
          Names_Two_Phase_Froude_Number));
   function Two_Phase_Froude_Number
     (Mass_Flux   : M.Measured;
      Density     : M.Measured;
      Diameter    : M.Measured;
      G           : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Two_Phase_Froude_Number,
          [Mass_Flux,
           Density,
           Diameter,
           G],
          Correlation,
          Names_Two_Phase_Froude_Number));
   function Two_Phase_Weber_Number
     (Mass_Flux : M.Measured;
      Density   : M.Measured;
      Diameter  : M.Measured;
      Sigma     : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Two_Phase_Weber_Number,
          [Mass_Flux,
           Density,
           Diameter,
           Sigma],
          M.No_Correlation,
          Names_Two_Phase_Weber_Number));
   function Two_Phase_Weber_Number
     (Mass_Flux   : M.Measured;
      Density     : M.Measured;
      Diameter    : M.Measured;
      Sigma       : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Two_Phase_Weber_Number,
          [Mass_Flux,
           Density,
           Diameter,
           Sigma],
          Correlation,
          Names_Two_Phase_Weber_Number));
end Ricemath_Fluid_Twophase.Friedel;
