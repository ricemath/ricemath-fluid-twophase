with Ricemath_Fluid_Twophase.Basic;
--  SPARK_Mode is Off: IEEE floating-point arithmetic.

package body Ricemath_Fluid_Twophase.Separated
  with SPARK_Mode => Off
is
   pragma Suppress (Validity_Check);
   pragma Suppress (Division_Check);
   package B is new Basic (Real, Properties);

   --  Keep the first failure; else the next check.
   function Next (C, N : Result) return Result
   is (if C.Success then N else C);

   function Density (Alpha : Real; Ph : Properties.Phases) return Real
   is (Alpha * Ph.Rho_Gas + (1.0 - Alpha) * Ph.Rho_Liquid);

   function Void_Weighted_Density
     (Alpha : Real; Ph : Properties.Phases) return Result
   is (Next
         (Validation.Fraction ("alpha", Alpha),
          Validation.Finite_Value (Density (Alpha, Ph))));

   function Momentum_Density
     (X, Alpha : Real; Ph : Properties.Phases) return Result
   is
      W : constant Real := 1.0 - X;
   begin
      return
        Next
          (Next
             (Validation.Fraction ("x", X),
              Validation.Open_Fraction ("alpha", Alpha)),
           Validation.Finite_Value
             (1.0
              / (X
                 * X
                 / (Alpha * Ph.Rho_Gas)
                 + W * W / ((1.0 - Alpha) * Ph.Rho_Liquid))));
   end Momentum_Density;

   function Conv (R : B.Result) return Result
   is (if R.Success
       then (Success => True, Value => R.Value)
       else (Success => False, Fault => R.Fault));

   function Safe (R : Result) return Real
   is (if R.Success then R.Value else 1.0);

   --  Checks, then both densities, then dp = G*(G/rho_out)-G*(G/rho_in).
   function Pressure_Change
     (Mass_Flux : Real; C, In_Rho, Out_Rho : Result) return Result
   is (Next
         (Next (Next (C, In_Rho), Out_Rho),
          Validation.Finite_Value
            (Mass_Flux
             * (Mass_Flux / Safe (Out_Rho))
             - Mass_Flux * (Mass_Flux / Safe (In_Rho)))));

   function Acceleration_Pressure_Change
     (Mass_Flux, X_In, Alpha_In : Real;
      Ph_In                     : Properties.Phases;
      X_Out, Alpha_Out          : Real;
      Ph_Out                    : Properties.Phases) return Result
   is (Pressure_Change
         (Mass_Flux,
          Next
            (Next
               (Next
                  (Validation.Positive_Value ("mass_flux", Mass_Flux),
                   Validation.Fraction ("x_in", X_In)),
                Validation.Open_Fraction ("alpha_in", Alpha_In)),
             Next
               (Validation.Fraction ("x_out", X_Out),
                Validation.Open_Fraction ("alpha_out", Alpha_Out))),
          Momentum_Density (X_In, Alpha_In, Ph_In),
          Momentum_Density (X_Out, Alpha_Out, Ph_Out)));

   function Homogeneous_Acceleration_Pressure_Change
     (Mass_Flux, X_In : Real;
      Ph_In           : Properties.Phases;
      X_Out           : Real;
      Ph_Out          : Properties.Phases) return Result
   is (Pressure_Change
         (Mass_Flux,
          Next
            (Next
               (Validation.Positive_Value ("mass_flux", Mass_Flux),
                Validation.Fraction ("x_in", X_In)),
             Validation.Fraction ("x_out", X_Out)),
          Conv (B.Homogeneous_Density (X_In, Ph_In)),
          Conv (B.Homogeneous_Density (X_Out, Ph_Out))));

   function Hydrostatic_Gradient
     (Alpha : Real; Ph : Properties.Phases; G, Sin_Angle : Real) return Result
   is (Next
         (Next
            (Next
               (Validation.Fraction ("alpha", Alpha),
                Validation.Positive_Value ("g", G)),
             Validation.Between ("sin_angle", Sin_Angle, -1.0, 1.0)),
          Validation.Finite_Value (Density (Alpha, Ph) * G * Sin_Angle)));

   function Velocity_Checks (X, Alpha, Mass_Flux : Real) return Result
   is (Next
         (Next
            (Validation.Fraction ("x", X),
             Validation.Open_Fraction ("alpha", Alpha)),
          Validation.Non_Negative ("mass_flux", Mass_Flux)));

   function Gas_Velocity
     (X, Alpha : Real; Ph : Properties.Phases; Mass_Flux : Real) return Result
   is
      C : constant Result := Velocity_Checks (X, Alpha, Mass_Flux);
   begin
      return
        (if C.Success
         then Validation.Finite_Value (Mass_Flux * X / (Ph.Rho_Gas * Alpha))
         else C);
   end Gas_Velocity;

   function Liquid_Velocity
     (X, Alpha : Real; Ph : Properties.Phases; Mass_Flux : Real) return Result
   is
      C : constant Result := Velocity_Checks (X, Alpha, Mass_Flux);
   begin
      return
        (if C.Success
         then
           Validation.Finite_Value
             (Mass_Flux * (1.0 - X) / (Ph.Rho_Liquid * (1.0 - Alpha)))
         else C);
   end Liquid_Velocity;
end Ricemath_Fluid_Twophase.Separated;
