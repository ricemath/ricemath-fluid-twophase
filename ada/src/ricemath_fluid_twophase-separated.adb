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

   function Void_Weighted_Density
     (Alpha : Real; Ph : Properties.Phases) return Result
   is
      C : constant Result := Validation.Fraction ("alpha", Alpha);
   begin
      return
        (if C.Success
         then
           Validation.Finite_Value
             (Alpha * Ph.Rho_Gas + (1.0 - Alpha) * Ph.Rho_Liquid)
         else C);
   end Void_Weighted_Density;

   function Momentum_Density
     (X, Alpha : Real; Ph : Properties.Phases) return Result
   is
      C : constant Result :=
        Next
          (Validation.Fraction ("x", X),
           Validation.Open_Fraction ("alpha", Alpha));
      W : constant Real := 1.0 - X;
   begin
      return
        (if C.Success
         then
           Validation.Finite_Value
             (1.0
              / (X
                 * X
                 / (Alpha * Ph.Rho_Gas)
                 + W * W / ((1.0 - Alpha) * Ph.Rho_Liquid)))
         else C);
   end Momentum_Density;

   function Conv (R : B.Result) return Result
   is (if R.Success
       then (Success => True, Value => R.Value)
       else (Success => False, Fault => R.Fault));

   function Pressure_Change
     (Mass_Flux : Real; In_Rho, Out_Rho : Result) return Result is
   begin
      if not In_Rho.Success then
         return In_Rho;
      elsif not Out_Rho.Success then
         return Out_Rho;
      end if;
      return
        Validation.Finite_Value
          (Mass_Flux
           * (Mass_Flux / Out_Rho.Value)
           - Mass_Flux * (Mass_Flux / In_Rho.Value));
   end Pressure_Change;

   function Acceleration_Pressure_Change
     (Mass_Flux, X_In, Alpha_In : Real;
      Ph_In                     : Properties.Phases;
      X_Out, Alpha_Out          : Real;
      Ph_Out                    : Properties.Phases) return Result
   is
      C : Result := Validation.Positive_Value ("mass_flux", Mass_Flux);
   begin
      C := Next (C, Validation.Fraction ("x_in", X_In));
      C := Next (C, Validation.Open_Fraction ("alpha_in", Alpha_In));
      C := Next (C, Validation.Fraction ("x_out", X_Out));
      C := Next (C, Validation.Open_Fraction ("alpha_out", Alpha_Out));
      if not C.Success then
         return C;
      end if;
      declare
         Rho_In : constant Result := Momentum_Density (X_In, Alpha_In, Ph_In);
      begin
         if not Rho_In.Success then
            return Rho_In;
         end if;
         return
           Pressure_Change
             (Mass_Flux, Rho_In, Momentum_Density (X_Out, Alpha_Out, Ph_Out));
      end;
   end Acceleration_Pressure_Change;

   function Homogeneous_Acceleration_Pressure_Change
     (Mass_Flux, X_In : Real;
      Ph_In           : Properties.Phases;
      X_Out           : Real;
      Ph_Out          : Properties.Phases) return Result
   is
      C : Result := Validation.Positive_Value ("mass_flux", Mass_Flux);
   begin
      C := Next (C, Validation.Fraction ("x_in", X_In));
      C := Next (C, Validation.Fraction ("x_out", X_Out));
      if not C.Success then
         return C;
      end if;
      declare
         Rho_In : constant Result :=
           Conv (B.Homogeneous_Density (X_In, Ph_In));
      begin
         if not Rho_In.Success then
            return Rho_In;
         end if;
         return
           Pressure_Change
             (Mass_Flux, Rho_In, Conv (B.Homogeneous_Density (X_Out, Ph_Out)));
      end;
   end Homogeneous_Acceleration_Pressure_Change;

   function Hydrostatic_Gradient
     (Alpha : Real; Ph : Properties.Phases; G, Sin_Angle : Real) return Result
   is
      C : Result := Validation.Fraction ("alpha", Alpha);
   begin
      C := Next (C, Validation.Positive_Value ("g", G));
      C := Next (C, Validation.Between ("sin_angle", Sin_Angle, -1.0, 1.0));
      if not C.Success then
         return C;
      end if;
      return
        Validation.Finite_Value
          ((Alpha * Ph.Rho_Gas + (1.0 - Alpha) * Ph.Rho_Liquid)
           * G
           * Sin_Angle);
   end Hydrostatic_Gradient;

   function Velocity_Checks (X, Alpha, Mass_Flux : Real) return Result is
      C : Result := Validation.Fraction ("x", X);
   begin
      C := Next (C, Validation.Open_Fraction ("alpha", Alpha));
      return Next (C, Validation.Non_Negative ("mass_flux", Mass_Flux));
   end Velocity_Checks;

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
