with Ada.Numerics.Generic_Elementary_Functions;
with Ricemath_Fluid_Twophase.Float_Helpers;
--  SPARK_Mode is Off: correlations use IEEE floating-point arithmetic.

package body Ricemath_Fluid_Twophase.Boiling_Condensation
  with SPARK_Mode => Off
is
   pragma Suppress (Validity_Check);
   pragma Suppress (Division_Check);
   package H is new Float_Helpers (Real);
   function Next (C, N : Result) return Result
   is (if C.Success then N else C);

   --  Coefficients round from f64, as in the Rust generic implementation.
   function C (X : Long_Float) return Real
   is (Real (X));
   package Fn is new Ada.Numerics.Generic_Elementary_Functions (Real);
   function Exp (X : Real) return Real
   is (Fn.Exp (X));
   function Log10 (X : Real) return Real
   is (Fn.Log (X, 10.0));

   function Thom_Void_Fraction (X, Gamma : Real) return Result is
      Check : constant Result :=
        Next
          (Validation.Fraction ("x", X),
           Validation.Positive_Value ("gamma", Gamma));
   begin
      if not Check.Success then
         return Check;
      end if;
      return Validation.Finite_Value (Gamma * X / (1.0 + X * (Gamma - 1.0)));
   end Thom_Void_Fraction;

   function Thom_Boiling_Superheat (Heat_Flux, Pressure : Real) return Result
   is
      Check : constant Result :=
        Next
          (Validation.Non_Negative ("heat_flux", Heat_Flux),
           Validation.Non_Negative ("pressure", Pressure));
   begin
      if not Check.Success then
         return Check;
      end if;
      return
        Validation.Finite_Value
          (C (0.02265) * H.Sqrt (Heat_Flux) * Exp (-Pressure / C (8.7E6)));
   end Thom_Boiling_Superheat;

   function Cooper_Pool_Boiling_Htc
     (P_R, Roughness_Um, Molar_Mass, Heat_Flux : Real) return Result
   is
      Check : constant Result :=
        Next
          (Next
             (Next
                (Validation.Open_Fraction ("p_r", P_R),
                 Validation.Positive_Value ("roughness_um", Roughness_Um)),
              Validation.Positive_Value ("molar_mass", Molar_Mass)),
           Validation.Positive_Value ("heat_flux", Heat_Flux));
   begin
      if not Check.Success then
         return Check;
      end if;
      return
        Validation.Finite_Value
          (55.0
           * H.Powf (P_R, C (0.12) - C (0.2) * Log10 (Roughness_Um))
           * H.Powf (-Log10 (P_R), C (-0.55))
           * H.Powf (Molar_Mass, -0.5)
           * H.Powf (Heat_Flux, C (0.67)));
   end Cooper_Pool_Boiling_Htc;

   function Chen_Enhancement_Factor (X_Tt : Real) return Result is
      Check : constant Result := Validation.Positive_Value ("x_tt", X_Tt);
   begin
      if not Check.Success then
         return Check;
      end if;
      if 1.0 / X_Tt <= C (0.1) then
         return (Success => True, Value => 1.0);
      end if;
      return
        Validation.Finite_Value
          (C (2.35) * H.Powf (1.0 / X_Tt + C (0.213), C (0.736)));
   end Chen_Enhancement_Factor;

   function Chen_Suppression_Factor (Re_Tp : Real) return Result is
      Check : constant Result := Validation.Non_Negative ("re_tp", Re_Tp);
   begin
      if not Check.Success then
         return Check;
      end if;
      return
        Validation.Finite_Value
          (1.0 / (1.0 + C (2.53E-6) * H.Powf (Re_Tp, C (1.17))));
   end Chen_Suppression_Factor;

   function Nusselt_Vertical_Condensation_Htc
     (Rho_Liquid, Rho_Gas, Mu_Liquid, K_Liquid, H_Fg, G, Length, Delta_T :
        Real) return Result
   is
      Check   : Result :=
        Next
          (Validation.Positive_Value ("rho_liquid", Rho_Liquid),
           Validation.Positive_Value ("rho_gas", Rho_Gas));
      Grouped : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      if Rho_Gas >= Rho_Liquid then
         return
           (Success => False,
            Fault   =>
              Invalid_Input_Error ("rho_gas", "must be less than rho_liquid"));
      end if;
      Check :=
        Next
          (Next
             (Next
                (Next
                   (Next
                      (Validation.Positive_Value ("mu_liquid", Mu_Liquid),
                       Validation.Positive_Value ("k_liquid", K_Liquid)),
                    Validation.Positive_Value ("h_fg", H_Fg)),
                 Validation.Positive_Value ("g", G)),
              Validation.Positive_Value ("length", Length)),
           Validation.Positive_Value ("delta_t", Delta_T));
      if not Check.Success then
         return Check;
      end if;
      Grouped :=
        (Rho_Liquid / Mu_Liquid)
        * ((Rho_Liquid - Rho_Gas) / Length)
        * (G / Delta_T)
        * H_Fg
        * K_Liquid
        * K_Liquid
        * K_Liquid;
      return Validation.Finite_Value (C (0.943) * H.Sqrt (H.Sqrt (Grouped)));
   end Nusselt_Vertical_Condensation_Htc;

   function Shah_Condensation_Htc (H_Liquid, X, P_R : Real) return Result is
      Check         : constant Result :=
        Next
          (Next
             (Validation.Non_Negative ("h_liquid", H_Liquid),
              Validation.Fraction ("x", X)),
           Validation.Open_Fraction ("p_r", P_R));
      First, Second : Real;
   begin
      if not Check.Success then
         return Check;
      end if;
      First := H.Powf (1.0 - X, C (0.8));
      Second :=
        C (3.8)
        * H.Powf (X, C (0.76))
        * H.Powf (1.0 - X, C (0.04))
        / H.Powf (P_R, C (0.38));
      return Validation.Finite_Value (H_Liquid * (First + Second));
   end Shah_Condensation_Htc;

   --  Measured overloads: the C exports of the capi crate, through Measured.
   Mn_x_tt                       : aliased constant String := "x_tt";
   Mn_re_tp                      : aliased constant String := "re_tp";
   Mn_p_r                        : aliased constant String := "p_r";
   Mn_roughness_um               : aliased constant String := "roughness_um";
   Mn_molar_mass                 : aliased constant String := "molar_mass";
   Mn_heat_flux                  : aliased constant String := "heat_flux";
   Names_Chen_Enhancement_Factor : constant M.Name_List :=
     [Mn_x_tt'Unchecked_Access];
   Names_Chen_Suppression_Factor : constant M.Name_List :=
     [Mn_re_tp'Unchecked_Access];
   Names_Cooper_Pool_Boiling_Htc : constant M.Name_List :=
     [Mn_p_r'Unchecked_Access,
      Mn_roughness_um'Unchecked_Access,
      Mn_molar_mass'Unchecked_Access,
      Mn_heat_flux'Unchecked_Access];

   function Chen_Enhancement_Factor (X_Tt : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Chen_Enhancement_Factor,
          [X_Tt],
          M.No_Correlation,
          Names_Chen_Enhancement_Factor));
   function Chen_Enhancement_Factor
     (X_Tt : M.Measured; Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Chen_Enhancement_Factor,
          [X_Tt],
          Correlation,
          Names_Chen_Enhancement_Factor));
   function Chen_Suppression_Factor (Re_Tp : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Chen_Suppression_Factor,
          [Re_Tp],
          M.No_Correlation,
          Names_Chen_Suppression_Factor));
   function Chen_Suppression_Factor
     (Re_Tp : M.Measured; Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Chen_Suppression_Factor,
          [Re_Tp],
          Correlation,
          Names_Chen_Suppression_Factor));
   function Cooper_Pool_Boiling_Htc
     (P_R          : M.Measured;
      Roughness_Um : M.Measured;
      Molar_Mass   : M.Measured;
      Heat_Flux    : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Cooper_Pool_Boiling_Htc,
          [P_R, Roughness_Um, Molar_Mass, Heat_Flux],
          M.No_Correlation,
          Names_Cooper_Pool_Boiling_Htc));
   function Cooper_Pool_Boiling_Htc
     (P_R          : M.Measured;
      Roughness_Um : M.Measured;
      Molar_Mass   : M.Measured;
      Heat_Flux    : M.Measured;
      Correlation  : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Cooper_Pool_Boiling_Htc,
          [P_R, Roughness_Um, Molar_Mass, Heat_Flux],
          Correlation,
          Names_Cooper_Pool_Boiling_Htc));
   Mn_rho_liquid                           : aliased constant String :=
     "rho_liquid";
   Mn_rho_gas                              : aliased constant String :=
     "rho_gas";
   Mn_mu_liquid                            : aliased constant String :=
     "mu_liquid";
   Mn_k_liquid                             : aliased constant String :=
     "k_liquid";
   Mn_h_fg                                 : aliased constant String := "h_fg";
   Mn_g                                    : aliased constant String := "g";
   Mn_length                               : aliased constant String :=
     "length";
   Mn_delta_t                              : aliased constant String :=
     "delta_t";
   Mn_h_liquid                             : aliased constant String :=
     "h_liquid";
   Mn_x                                    : aliased constant String := "x";
   Mn_pressure                             : aliased constant String :=
     "pressure";
   Mn_gamma                                : aliased constant String :=
     "gamma";
   Names_Nusselt_Vertical_Condensation_Htc : constant M.Name_List :=
     [Mn_rho_liquid'Unchecked_Access,
      Mn_rho_gas'Unchecked_Access,
      Mn_mu_liquid'Unchecked_Access,
      Mn_k_liquid'Unchecked_Access,
      Mn_h_fg'Unchecked_Access,
      Mn_g'Unchecked_Access,
      Mn_length'Unchecked_Access,
      Mn_delta_t'Unchecked_Access];
   Names_Shah_Condensation_Htc             : constant M.Name_List :=
     [Mn_h_liquid'Unchecked_Access,
      Mn_x'Unchecked_Access,
      Mn_p_r'Unchecked_Access];
   Names_Thom_Boiling_Superheat            : constant M.Name_List :=
     [Mn_heat_flux'Unchecked_Access, Mn_pressure'Unchecked_Access];
   Names_Thom_Void_Fraction                : constant M.Name_List :=
     [Mn_x'Unchecked_Access, Mn_gamma'Unchecked_Access];

   function Nusselt_Vertical_Condensation_Htc
     (Rho_Liquid : M.Measured;
      Rho_Gas    : M.Measured;
      Mu_Liquid  : M.Measured;
      K_Liquid   : M.Measured;
      H_Fg       : M.Measured;
      G          : M.Measured;
      Length     : M.Measured;
      Delta_T    : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Nusselt_Vertical_Condensation_Htc,
          [Rho_Liquid, Rho_Gas, Mu_Liquid, K_Liquid, H_Fg, G, Length, Delta_T],
          M.No_Correlation,
          Names_Nusselt_Vertical_Condensation_Htc));
   function Nusselt_Vertical_Condensation_Htc
     (Rho_Liquid  : M.Measured;
      Rho_Gas     : M.Measured;
      Mu_Liquid   : M.Measured;
      K_Liquid    : M.Measured;
      H_Fg        : M.Measured;
      G           : M.Measured;
      Length      : M.Measured;
      Delta_T     : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Nusselt_Vertical_Condensation_Htc,
          [Rho_Liquid, Rho_Gas, Mu_Liquid, K_Liquid, H_Fg, G, Length, Delta_T],
          Correlation,
          Names_Nusselt_Vertical_Condensation_Htc));
   function Shah_Condensation_Htc
     (H_Liquid : M.Measured; X : M.Measured; P_R : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Shah_Condensation_Htc,
          [H_Liquid, X, P_R],
          M.No_Correlation,
          Names_Shah_Condensation_Htc));
   function Shah_Condensation_Htc
     (H_Liquid    : M.Measured;
      X           : M.Measured;
      P_R         : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Shah_Condensation_Htc,
          [H_Liquid, X, P_R],
          Correlation,
          Names_Shah_Condensation_Htc));
   function Thom_Boiling_Superheat
     (Heat_Flux : M.Measured; Pressure : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Thom_Boiling_Superheat,
          [Heat_Flux, Pressure],
          M.No_Correlation,
          Names_Thom_Boiling_Superheat));
   function Thom_Boiling_Superheat
     (Heat_Flux   : M.Measured;
      Pressure    : M.Measured;
      Correlation : M.Correlation_Matrix) return M.Outcome
   is (M.Propagate
         (M.Thom_Boiling_Superheat,
          [Heat_Flux, Pressure],
          Correlation,
          Names_Thom_Boiling_Superheat));
   function Thom_Void_Fraction
     (X : M.Measured; Gamma : M.Measured) return M.Outcome
   is (M.Propagate
         (M.Thom_Void_Fraction,
          [X, Gamma],
          M.No_Correlation,
          Names_Thom_Void_Fraction));
   function Thom_Void_Fraction
     (X : M.Measured; Gamma : M.Measured; Correlation : M.Correlation_Matrix)
      return M.Outcome
   is (M.Propagate
         (M.Thom_Void_Fraction,
          [X, Gamma],
          Correlation,
          Names_Thom_Void_Fraction));
end Ricemath_Fluid_Twophase.Boiling_Condensation;
