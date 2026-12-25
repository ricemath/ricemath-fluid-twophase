with Ricemath_Fluid_Twophase.Float_Helpers;
--  SPARK_Mode is Off: IEEE floating-point arithmetic.

package body Ricemath_Fluid_Twophase.Void_Drift
  with SPARK_Mode => Off
is
   pragma Suppress (Validity_Check);
   pragma Suppress (Division_Check);
   package H is new Float_Helpers (Real);
   function Next (C, N : Result) return Result
   is (if C.Success then N else C);
   function Pos (Name : String; V : Real; Prev : Result) return Result
   is (Next (Prev, Validation.Positive_Value (Name, V)));
   function Const (C : Long_Float) return Real
   is (Real (C));
   function Drift_Fraction
     (X : Real; Ph : Properties.Phases; Mass_Flux, C0, Vgj : Real)
      return Result
   is (Validation.Finite_Value
         (X
          / (C0
             * (X + (1.0 - X) * (Ph.Rho_Gas / Ph.Rho_Liquid))
             + Ph.Rho_Gas * Vgj / Mass_Flux)));
   function Drift_Scale (Ph : Properties.Phases; Sigma, G : Real) return Real
   is (H.Sqrt
         (H.Sqrt
            (G
             * Sigma
             * ((Ph.Rho_Liquid - Ph.Rho_Gas) / Ph.Rho_Liquid)
             / Ph.Rho_Liquid)));
   function Drift_Flux_Void_Fraction
     (X : Real; Ph : Properties.Phases; Mass_Flux, C0, Drift_Velocity : Real)
      return Result
   is (Next
         (Next
            (Next
               (Next
                  (Validation.Fraction ("x", X),
                   Validation.Positive_Value ("mass_flux", Mass_Flux)),
                Validation.Between ("c0", C0, 1.0, Real'Last)),
             Validation.Non_Negative ("drift_velocity", Drift_Velocity)),
          Drift_Fraction (X, Ph, Mass_Flux, C0, Drift_Velocity)));
   function Rouhani_Axelsson_Void_Fraction
     (X : Real; Ph : Properties.Phases; Sigma, Mass_Flux, G : Real)
      return Result
   is
      W   : constant Real := 1.0 - X;
      C0  : constant Real := 1.0 + Const (0.12) * W;
      Vgj : constant Real := Const (1.18) * W * Drift_Scale (Ph, Sigma, G);
   begin
      return
        Next
          (Pos
             ("g",
              G,
              Pos
                ("mass_flux",
                 Mass_Flux,
                 Pos ("sigma", Sigma, Validation.Fraction ("x", X)))),
           Drift_Fraction (X, Ph, Mass_Flux, C0, Vgj));
   end Rouhani_Axelsson_Void_Fraction;
   function Gregory_Scott_Void_Fraction
     (X : Real; Ph : Properties.Phases) return Result
   is (Next
         (Validation.Fraction ("x", X),
          Drift_Fraction (X, Ph, 1.0, Const (1.19), 0.0)));
   function Nicklin_Wilkes_Davidson_Void_Fraction
     (X : Real; Ph : Properties.Phases; Mass_Flux, Diameter, G : Real)
      return Result
   is (Next
         (Pos
            ("g",
             G,
             Pos
               ("diameter",
                Diameter,
                Pos ("mass_flux", Mass_Flux, Validation.Fraction ("x", X)))),
          Drift_Fraction
            (X,
             Ph,
             Mass_Flux,
             Const (1.2),
             Const (0.35) * H.Sqrt (G * Diameter))));
   function Dix_Void_Fraction
     (X : Real; Ph : Properties.Phases; Sigma, Mass_Flux, G : Real)
      return Result
   is
      W     : constant Real := 1.0 - X;
      Ratio : constant Real := Ph.Rho_Gas / Ph.Rho_Liquid;
      Den   : constant Real := X + W * Ratio;
      Beta  : constant Real := X / Den;
      --  1 - beta without the cancellation near beta = 1.
      Omb   : constant Real := W * Ratio / Den;
      B     : constant Real := H.Powf (Ratio, Const (0.1));
      C0    : constant Real := Beta + H.Powf (Beta, 1.0 - B) * H.Powf (Omb, B);
      Vgj   : constant Real := Const (2.9) * Drift_Scale (Ph, Sigma, G);
   begin
      return
        Next
          (Pos
             ("g",
              G,
              Pos
                ("mass_flux",
                 Mass_Flux,
                 Pos ("sigma", Sigma, Validation.Fraction ("x", X)))),
           Drift_Fraction (X, Ph, Mass_Flux, C0, Vgj));
   end Dix_Void_Fraction;
   function Rouhani_Axelsson_2_Void_Fraction
     (X : Real; Ph : Properties.Phases; Sigma, Mass_Flux, Diameter, G : Real)
      return Result
   is
      W   : constant Real := 1.0 - X;
      C0  : constant Real :=
        1.0
        + Const (0.2)
          * W
          * H.Sqrt (H.Sqrt (G * Diameter))
          * H.Sqrt (Ph.Rho_Liquid / Mass_Flux);
      Vgj : constant Real := Const (1.18) * W * Drift_Scale (Ph, Sigma, G);
   begin
      return
        Next
          (Pos
             ("g",
              G,
              Pos
                ("diameter",
                 Diameter,
                 Pos
                   ("mass_flux",
                    Mass_Flux,
                    Pos ("sigma", Sigma, Validation.Fraction ("x", X))))),
           Drift_Fraction (X, Ph, Mass_Flux, C0, Vgj));
   end Rouhani_Axelsson_2_Void_Fraction;

   --  Measured overloads: the C exports of the capi crate, through Measured.
   Mn_x                              : aliased constant String := "x";
   Mn_rho_liquid                     : aliased constant String := "rho_liquid";
   Mn_rho_gas                        : aliased constant String := "rho_gas";
   Mn_mu_liquid                      : aliased constant String := "mu_liquid";
   Mn_mu_gas                         : aliased constant String := "mu_gas";
   Mn_sigma                          : aliased constant String := "sigma";
   Mn_mass_flux                      : aliased constant String := "mass_flux";
   Mn_g                              : aliased constant String := "g";
   Mn_c0                             : aliased constant String := "c0";
   Mn_drift_velocity                 : aliased constant String :=
     "drift_velocity";
   Names_Dix_Void_Fraction           : constant M.Name_List :=
     [Mn_x'Unchecked_Access,
      Mn_rho_liquid'Unchecked_Access,
      Mn_rho_gas'Unchecked_Access,
      Mn_mu_liquid'Unchecked_Access,
      Mn_mu_gas'Unchecked_Access,
      Mn_sigma'Unchecked_Access,
      Mn_mass_flux'Unchecked_Access,
      Mn_g'Unchecked_Access];
   Names_Drift_Flux_Void_Fraction    : constant M.Name_List :=
     [Mn_x'Unchecked_Access,
      Mn_rho_liquid'Unchecked_Access,
      Mn_rho_gas'Unchecked_Access,
      Mn_mu_liquid'Unchecked_Access,
      Mn_mu_gas'Unchecked_Access,
      Mn_mass_flux'Unchecked_Access,
      Mn_c0'Unchecked_Access,
      Mn_drift_velocity'Unchecked_Access];
   Names_Gregory_Scott_Void_Fraction : constant M.Name_List :=
     [Mn_x'Unchecked_Access,
      Mn_rho_liquid'Unchecked_Access,
      Mn_rho_gas'Unchecked_Access,
      Mn_mu_liquid'Unchecked_Access,
      Mn_mu_gas'Unchecked_Access];

   function Dix_Void_Fraction
     (X         : M.Measured;
      Ph        : Measured_Phases;
      Sigma     : M.Measured;
      Mass_Flux : M.Measured;
      G         : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Dix_Void_Fraction,
          [X,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           Sigma,
           Mass_Flux,
           G],
          M.No_Correlation,
          Names_Dix_Void_Fraction));
   function Dix_Void_Fraction
     (X           : M.Measured;
      Ph          : Measured_Phases;
      Sigma       : M.Measured;
      Mass_Flux   : M.Measured;
      G           : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Dix_Void_Fraction,
          [X,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           Sigma,
           Mass_Flux,
           G],
          Correlation,
          Names_Dix_Void_Fraction));
   function Drift_Flux_Void_Fraction
     (X              : M.Measured;
      Ph             : Measured_Phases;
      Mass_Flux      : M.Measured;
      C0             : M.Measured;
      Drift_Velocity : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Drift_Flux_Void_Fraction,
          [X,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           Mass_Flux,
           C0,
           Drift_Velocity],
          M.No_Correlation,
          Names_Drift_Flux_Void_Fraction));
   function Drift_Flux_Void_Fraction
     (X              : M.Measured;
      Ph             : Measured_Phases;
      Mass_Flux      : M.Measured;
      C0             : M.Measured;
      Drift_Velocity : M.Measured;
      Correlation    : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Drift_Flux_Void_Fraction,
          [X,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           Mass_Flux,
           C0,
           Drift_Velocity],
          Correlation,
          Names_Drift_Flux_Void_Fraction));
   function Gregory_Scott_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases) return M.Outcome
   is (M.Propagate
         (M.Gregory_Scott_Void_Fraction,
          [X, Ph.Rho_Liquid, Ph.Rho_Gas, Ph.Mu_Liquid, Ph.Mu_Gas],
          M.No_Correlation,
          Names_Gregory_Scott_Void_Fraction));
   function Gregory_Scott_Void_Fraction
     (X : M.Measured; Ph : Measured_Phases; Correlation : M.Correlation_Matrix)
      return M.Outcome
   is (M.Propagate
         (M.Gregory_Scott_Void_Fraction,
          [X, Ph.Rho_Liquid, Ph.Rho_Gas, Ph.Mu_Liquid, Ph.Mu_Gas],
          Correlation,
          Names_Gregory_Scott_Void_Fraction));
   Mn_diameter                                 : aliased constant String :=
     "diameter";
   Names_Nicklin_Wilkes_Davidson_Void_Fraction : constant M.Name_List :=
     [Mn_x'Unchecked_Access,
      Mn_rho_liquid'Unchecked_Access,
      Mn_rho_gas'Unchecked_Access,
      Mn_mu_liquid'Unchecked_Access,
      Mn_mu_gas'Unchecked_Access,
      Mn_mass_flux'Unchecked_Access,
      Mn_diameter'Unchecked_Access,
      Mn_g'Unchecked_Access];
   Names_Rouhani_Axelsson_Void_Fraction        : constant M.Name_List :=
     [Mn_x'Unchecked_Access,
      Mn_rho_liquid'Unchecked_Access,
      Mn_rho_gas'Unchecked_Access,
      Mn_mu_liquid'Unchecked_Access,
      Mn_mu_gas'Unchecked_Access,
      Mn_sigma'Unchecked_Access,
      Mn_mass_flux'Unchecked_Access,
      Mn_g'Unchecked_Access];
   Names_Rouhani_Axelsson_2_Void_Fraction      : constant M.Name_List :=
     [Mn_x'Unchecked_Access,
      Mn_rho_liquid'Unchecked_Access,
      Mn_rho_gas'Unchecked_Access,
      Mn_mu_liquid'Unchecked_Access,
      Mn_mu_gas'Unchecked_Access,
      Mn_sigma'Unchecked_Access,
      Mn_mass_flux'Unchecked_Access,
      Mn_diameter'Unchecked_Access,
      Mn_g'Unchecked_Access];

   function Nicklin_Wilkes_Davidson_Void_Fraction
     (X         : M.Measured;
      Ph        : Measured_Phases;
      Mass_Flux : M.Measured;
      Diameter  : M.Measured;
      G         : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Nicklin_Wilkes_Davidson_Void_Fraction,
          [X,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           Mass_Flux,
           Diameter,
           G],
          M.No_Correlation,
          Names_Nicklin_Wilkes_Davidson_Void_Fraction));
   function Nicklin_Wilkes_Davidson_Void_Fraction
     (X           : M.Measured;
      Ph          : Measured_Phases;
      Mass_Flux   : M.Measured;
      Diameter    : M.Measured;
      G           : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Nicklin_Wilkes_Davidson_Void_Fraction,
          [X,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           Mass_Flux,
           Diameter,
           G],
          Correlation,
          Names_Nicklin_Wilkes_Davidson_Void_Fraction));
   function Rouhani_Axelsson_Void_Fraction
     (X         : M.Measured;
      Ph        : Measured_Phases;
      Sigma     : M.Measured;
      Mass_Flux : M.Measured;
      G         : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Rouhani_Axelsson_Void_Fraction,
          [X,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           Sigma,
           Mass_Flux,
           G],
          M.No_Correlation,
          Names_Rouhani_Axelsson_Void_Fraction));
   function Rouhani_Axelsson_Void_Fraction
     (X           : M.Measured;
      Ph          : Measured_Phases;
      Sigma       : M.Measured;
      Mass_Flux   : M.Measured;
      G           : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Rouhani_Axelsson_Void_Fraction,
          [X,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           Sigma,
           Mass_Flux,
           G],
          Correlation,
          Names_Rouhani_Axelsson_Void_Fraction));
   function Rouhani_Axelsson_2_Void_Fraction
     (X         : M.Measured;
      Ph        : Measured_Phases;
      Sigma     : M.Measured;
      Mass_Flux : M.Measured;
      Diameter  : M.Measured;
      G         : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Rouhani_Axelsson_2_Void_Fraction,
          [X,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           Sigma,
           Mass_Flux,
           Diameter,
           G],
          M.No_Correlation,
          Names_Rouhani_Axelsson_2_Void_Fraction));
   function Rouhani_Axelsson_2_Void_Fraction
     (X           : M.Measured;
      Ph          : Measured_Phases;
      Sigma       : M.Measured;
      Mass_Flux   : M.Measured;
      Diameter    : M.Measured;
      G           : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Rouhani_Axelsson_2_Void_Fraction,
          [X,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           Sigma,
           Mass_Flux,
           Diameter,
           G],
          Correlation,
          Names_Rouhani_Axelsson_2_Void_Fraction));
end Ricemath_Fluid_Twophase.Void_Drift;
