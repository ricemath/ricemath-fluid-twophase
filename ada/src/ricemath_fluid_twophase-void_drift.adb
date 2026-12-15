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
end Ricemath_Fluid_Twophase.Void_Drift;
