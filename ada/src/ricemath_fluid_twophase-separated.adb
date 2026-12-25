with Ricemath_Fluid_Twophase.Basic;
--  SPARK_Mode is Off: IEEE floating-point arithmetic.

package body Ricemath_Fluid_Twophase.Separated
  with SPARK_Mode => Off
is
   pragma Suppress (Validity_Check);
   pragma Suppress (Division_Check);
   package B is new Basic (Real, Properties);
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
   is (Next
         (Next
            (Validation.Fraction ("x", X),
             Validation.Open_Fraction ("alpha", Alpha)),
          Validation.Finite_Value
            (1.0
             / (X
                * X
                / (Alpha * Ph.Rho_Gas)
                + (1.0 - X) * (1.0 - X) / ((1.0 - Alpha) * Ph.Rho_Liquid)))));
   function Conv (R : B.Result) return Result
   is (if R.Success
       then (Success => True, Value => R.Value)
       else (Success => False, Fault => R.Fault));
   function Safe (R : Result) return Real
   is (if R.Success then R.Value else 1.0);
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
   is (Next
         (Velocity_Checks (X, Alpha, Mass_Flux),
          Validation.Finite_Value (Mass_Flux * X / (Ph.Rho_Gas * Alpha))));
   function Liquid_Velocity
     (X, Alpha : Real; Ph : Properties.Phases; Mass_Flux : Real) return Result
   is (Next
         (Velocity_Checks (X, Alpha, Mass_Flux),
          Validation.Finite_Value
            (Mass_Flux * (1.0 - X) / (Ph.Rho_Liquid * (1.0 - Alpha)))));

   --  Measured overloads: the C exports of the capi crate, through Measured.
   Mn_mass_flux                       : aliased constant String := "mass_flux";
   Mn_x_in                            : aliased constant String := "x_in";
   Mn_alpha_in                        : aliased constant String := "alpha_in";
   Mn_rho_liquid_in                   : aliased constant String :=
     "rho_liquid_in";
   Mn_rho_gas_in                      : aliased constant String :=
     "rho_gas_in";
   Mn_mu_liquid_in                    : aliased constant String :=
     "mu_liquid_in";
   Mn_mu_gas_in                       : aliased constant String := "mu_gas_in";
   Mn_x_out                           : aliased constant String := "x_out";
   Mn_alpha_out                       : aliased constant String := "alpha_out";
   Mn_rho_liquid_out                  : aliased constant String :=
     "rho_liquid_out";
   Mn_rho_gas_out                     : aliased constant String :=
     "rho_gas_out";
   Mn_mu_liquid_out                   : aliased constant String :=
     "mu_liquid_out";
   Mn_mu_gas_out                      : aliased constant String :=
     "mu_gas_out";
   Mn_x                               : aliased constant String := "x";
   Mn_alpha                           : aliased constant String := "alpha";
   Mn_rho_liquid                      : aliased constant String :=
     "rho_liquid";
   Mn_rho_gas                         : aliased constant String := "rho_gas";
   Mn_mu_liquid                       : aliased constant String := "mu_liquid";
   Mn_mu_gas                          : aliased constant String := "mu_gas";
   Names_Acceleration_Pressure_Change : constant M.Name_List :=
     [Mn_mass_flux'Unchecked_Access,
      Mn_x_in'Unchecked_Access,
      Mn_alpha_in'Unchecked_Access,
      Mn_rho_liquid_in'Unchecked_Access,
      Mn_rho_gas_in'Unchecked_Access,
      Mn_mu_liquid_in'Unchecked_Access,
      Mn_mu_gas_in'Unchecked_Access,
      Mn_x_out'Unchecked_Access,
      Mn_alpha_out'Unchecked_Access,
      Mn_rho_liquid_out'Unchecked_Access,
      Mn_rho_gas_out'Unchecked_Access,
      Mn_mu_liquid_out'Unchecked_Access,
      Mn_mu_gas_out'Unchecked_Access];
   Names_Gas_Velocity                 : constant M.Name_List :=
     [Mn_x'Unchecked_Access,
      Mn_alpha'Unchecked_Access,
      Mn_rho_liquid'Unchecked_Access,
      Mn_rho_gas'Unchecked_Access,
      Mn_mu_liquid'Unchecked_Access,
      Mn_mu_gas'Unchecked_Access,
      Mn_mass_flux'Unchecked_Access];

   function Acceleration_Pressure_Change
     (Mass_Flux : M.Measured;
      X_In      : M.Measured;
      Alpha_In  : M.Measured;
      Ph_In     : Measured_Phases;
      X_Out     : M.Measured;
      Alpha_Out : M.Measured;
      Ph_Out    : Measured_Phases) return M.Outcome
   is (M.Propagate
         (M.Acceleration_Pressure_Change,
          [Mass_Flux,
           X_In,
           Alpha_In,
           Ph_In.Rho_Liquid,
           Ph_In.Rho_Gas,
           Ph_In.Mu_Liquid,
           Ph_In.Mu_Gas,
           X_Out,
           Alpha_Out,
           Ph_Out.Rho_Liquid,
           Ph_Out.Rho_Gas,
           Ph_Out.Mu_Liquid,
           Ph_Out.Mu_Gas],
          M.No_Correlation,
          Names_Acceleration_Pressure_Change));
   function Acceleration_Pressure_Change
     (Mass_Flux   : M.Measured;
      X_In        : M.Measured;
      Alpha_In    : M.Measured;
      Ph_In       : Measured_Phases;
      X_Out       : M.Measured;
      Alpha_Out   : M.Measured;
      Ph_Out      : Measured_Phases;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Acceleration_Pressure_Change,
          [Mass_Flux,
           X_In,
           Alpha_In,
           Ph_In.Rho_Liquid,
           Ph_In.Rho_Gas,
           Ph_In.Mu_Liquid,
           Ph_In.Mu_Gas,
           X_Out,
           Alpha_Out,
           Ph_Out.Rho_Liquid,
           Ph_Out.Rho_Gas,
           Ph_Out.Mu_Liquid,
           Ph_Out.Mu_Gas],
          Correlation,
          Names_Acceleration_Pressure_Change));
   function Gas_Velocity
     (X         : M.Measured;
      Alpha     : M.Measured;
      Ph        : Measured_Phases;
      Mass_Flux : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Gas_Velocity,
          [X,
           Alpha,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           Mass_Flux],
          M.No_Correlation,
          Names_Gas_Velocity));
   function Gas_Velocity
     (X           : M.Measured;
      Alpha       : M.Measured;
      Ph          : Measured_Phases;
      Mass_Flux   : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Gas_Velocity,
          [X,
           Alpha,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           Mass_Flux],
          Correlation,
          Names_Gas_Velocity));
   Mn_g : aliased constant String := "g";
   Mn_sin_angle : aliased constant String := "sin_angle";
   Names_Homogeneous_Acceleration_Pressure_Change : constant M.Name_List :=
     [Mn_mass_flux'Unchecked_Access,
      Mn_x_in'Unchecked_Access,
      Mn_rho_liquid_in'Unchecked_Access,
      Mn_rho_gas_in'Unchecked_Access,
      Mn_mu_liquid_in'Unchecked_Access,
      Mn_mu_gas_in'Unchecked_Access,
      Mn_x_out'Unchecked_Access,
      Mn_rho_liquid_out'Unchecked_Access,
      Mn_rho_gas_out'Unchecked_Access,
      Mn_mu_liquid_out'Unchecked_Access,
      Mn_mu_gas_out'Unchecked_Access];
   Names_Hydrostatic_Gradient : constant M.Name_List :=
     [Mn_alpha'Unchecked_Access,
      Mn_rho_liquid'Unchecked_Access,
      Mn_rho_gas'Unchecked_Access,
      Mn_mu_liquid'Unchecked_Access,
      Mn_mu_gas'Unchecked_Access,
      Mn_g'Unchecked_Access,
      Mn_sin_angle'Unchecked_Access];
   Names_Liquid_Velocity : constant M.Name_List :=
     [Mn_x'Unchecked_Access,
      Mn_alpha'Unchecked_Access,
      Mn_rho_liquid'Unchecked_Access,
      Mn_rho_gas'Unchecked_Access,
      Mn_mu_liquid'Unchecked_Access,
      Mn_mu_gas'Unchecked_Access,
      Mn_mass_flux'Unchecked_Access];
   Names_Momentum_Density : constant M.Name_List :=
     [Mn_x'Unchecked_Access,
      Mn_alpha'Unchecked_Access,
      Mn_rho_liquid'Unchecked_Access,
      Mn_rho_gas'Unchecked_Access,
      Mn_mu_liquid'Unchecked_Access,
      Mn_mu_gas'Unchecked_Access];
   Names_Void_Weighted_Density : constant M.Name_List :=
     [Mn_alpha'Unchecked_Access,
      Mn_rho_liquid'Unchecked_Access,
      Mn_rho_gas'Unchecked_Access,
      Mn_mu_liquid'Unchecked_Access,
      Mn_mu_gas'Unchecked_Access];

   function Homogeneous_Acceleration_Pressure_Change
     (Mass_Flux : M.Measured;
      X_In      : M.Measured;
      Ph_In     : Measured_Phases;
      X_Out     : M.Measured;
      Ph_Out    : Measured_Phases) return M.Outcome
   is (M.Propagate
         (M.Homogeneous_Acceleration_Pressure_Change,
          [Mass_Flux,
           X_In,
           Ph_In.Rho_Liquid,
           Ph_In.Rho_Gas,
           Ph_In.Mu_Liquid,
           Ph_In.Mu_Gas,
           X_Out,
           Ph_Out.Rho_Liquid,
           Ph_Out.Rho_Gas,
           Ph_Out.Mu_Liquid,
           Ph_Out.Mu_Gas],
          M.No_Correlation,
          Names_Homogeneous_Acceleration_Pressure_Change));
   function Homogeneous_Acceleration_Pressure_Change
     (Mass_Flux   : M.Measured;
      X_In        : M.Measured;
      Ph_In       : Measured_Phases;
      X_Out       : M.Measured;
      Ph_Out      : Measured_Phases;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Homogeneous_Acceleration_Pressure_Change,
          [Mass_Flux,
           X_In,
           Ph_In.Rho_Liquid,
           Ph_In.Rho_Gas,
           Ph_In.Mu_Liquid,
           Ph_In.Mu_Gas,
           X_Out,
           Ph_Out.Rho_Liquid,
           Ph_Out.Rho_Gas,
           Ph_Out.Mu_Liquid,
           Ph_Out.Mu_Gas],
          Correlation,
          Names_Homogeneous_Acceleration_Pressure_Change));
   function Hydrostatic_Gradient
     (Alpha     : M.Measured;
      Ph        : Measured_Phases;
      G         : M.Measured;
      Sin_Angle : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Hydrostatic_Gradient,
          [Alpha,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           G,
           Sin_Angle],
          M.No_Correlation,
          Names_Hydrostatic_Gradient));
   function Hydrostatic_Gradient
     (Alpha       : M.Measured;
      Ph          : Measured_Phases;
      G           : M.Measured;
      Sin_Angle   : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Hydrostatic_Gradient,
          [Alpha,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           G,
           Sin_Angle],
          Correlation,
          Names_Hydrostatic_Gradient));
   function Liquid_Velocity
     (X         : M.Measured;
      Alpha     : M.Measured;
      Ph        : Measured_Phases;
      Mass_Flux : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Liquid_Velocity,
          [X,
           Alpha,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           Mass_Flux],
          M.No_Correlation,
          Names_Liquid_Velocity));
   function Liquid_Velocity
     (X           : M.Measured;
      Alpha       : M.Measured;
      Ph          : Measured_Phases;
      Mass_Flux   : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Liquid_Velocity,
          [X,
           Alpha,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas,
           Mass_Flux],
          Correlation,
          Names_Liquid_Velocity));
   function Momentum_Density
     (X     : M.Measured;
      Alpha : M.Measured;
      Ph    : Measured_Phases) return M.Outcome
   is (M.Propagate
         (M.Momentum_Density,
          [X,
           Alpha,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas],
          M.No_Correlation,
          Names_Momentum_Density));
   function Momentum_Density
     (X           : M.Measured;
      Alpha       : M.Measured;
      Ph          : Measured_Phases;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Momentum_Density,
          [X,
           Alpha,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas],
          Correlation,
          Names_Momentum_Density));
   function Void_Weighted_Density
     (Alpha : M.Measured;
      Ph    : Measured_Phases) return M.Outcome
   is (M.Propagate
         (M.Void_Weighted_Density,
          [Alpha,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas],
          M.No_Correlation,
          Names_Void_Weighted_Density));
   function Void_Weighted_Density
     (Alpha       : M.Measured;
      Ph          : Measured_Phases;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Void_Weighted_Density,
          [Alpha,
           Ph.Rho_Liquid,
           Ph.Rho_Gas,
           Ph.Mu_Liquid,
           Ph.Mu_Gas],
          Correlation,
          Names_Void_Weighted_Density));
end Ricemath_Fluid_Twophase.Separated;
