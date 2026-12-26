with Interfaces.C;
with System;

package body Ricemath_Fluid_Twophase.Measured
  with SPARK_Mode => Off
is

   use type Interfaces.C.char;
   use type Interfaces.C.size_t;

   --  Same layout as rm_fluidtwophase_error_detail of the C header.
   type C_Detail is record
      Code           : Interfaces.C.int;
      Set            : Interfaces.C.unsigned;
      Expected       : Interfaces.Unsigned_64;
      Found          : Interfaces.Unsigned_64;
      Index          : Interfaces.Unsigned_64;
      Expected_Value : Long_Float;
      Found_Value    : Long_Float;
      Field          : Interfaces.C.char_array (0 .. 31);
      Reason         : Interfaces.C.char_array (0 .. 127);
   end record
   with Convention => C;

   Status_Invalid_Input : constant C_Int := 1;
   Status_Unavailable   : constant C_Int := 6;

   function Is_Available (R : Measured_Result) return Boolean
   is (R.Stored_Note.Kind /= Unavailable);

   function Value (R : Measured_Result) return Long_Float is
   begin
      if not Is_Available (R) then
         raise Unavailable_Value with "value is unavailable";
      end if;
      return R.Stored_Value;
   end Value;

   function Std_Dev (R : Measured_Result) return Long_Float is
   begin
      if not Is_Available (R) then
         raise Unavailable_Value with "std_dev is unavailable";
      end if;
      return R.Stored_Std_Dev;
   end Std_Dev;

   function Gradient (R : Measured_Result) return Gradient_Vector
   is (R.Stored_Grad);

   function Note_Of (R : Measured_Result) return Note
   is (R.Stored_Note);

   function Note_Text (N : Note; Names : Name_List) return String is
   begin
      case N.Kind is
         when No_Note     =>
            return "";

         when Unavailable =>
            return "unavailable";

         when Near_Limit  =>
            if N.Input in Names'Range then
               return "near_limit: " & Names (N.Input).all;
            else
               return "near_limit";
            end if;
      end case;
   end Note_Text;

   function Image (R : Measured_Result; Names : Name_List) return String is
      Text : constant String := Note_Text (R.Stored_Note, Names);
   begin
      if not Is_Available (R) then
         return "unavailable";
      end if;
      declare
         Core : constant String :=
           R.Stored_Value'Image & " +/-" & R.Stored_Std_Dev'Image;
      begin
         if Text = "" then
            return Core;
         else
            return Core & " (" & Text & ")";
         end if;
      end;
   end Image;

   function To_Ada (Chars : Interfaces.C.char_array) return String is
      Last : Natural := 0;
   begin
      for I in Chars'Range loop
         exit when Chars (I) = Interfaces.C.nul;
         Last := Last + 1;
      end loop;
      declare
         Text : String (1 .. Last);
      begin
         for I in 1 .. Last loop
            Text (I) :=
              Character (Chars (Chars'First + Interfaces.C.size_t (I - 1)));
         end loop;
         return Text;
      end;
   end To_Ada;

   function Clip (S : String) return String
   is (if S'Length > Max_Text
       then S (S'First .. S'First + Max_Text - 1)
       else S);

   function Zivi_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_zivi_void_fraction_propagate";
   function Chisholm_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_chisholm_void_fraction_propagate";
   function Smith_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_smith_void_fraction_propagate";
   function Armand_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_armand_void_fraction_propagate";
   function Lockhart_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name =>
       "rm_fluidtwophase_lockhart_martinelli_void_fraction_propagate";
   function Fauske_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_fauske_void_fraction_propagate";
   function Huq_Loth_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_huq_loth_void_fraction_propagate";
   function Baroczy_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_baroczy_void_fraction_propagate";

   function Acceleration_Pressure_Change_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name =>
       "rm_fluidtwophase_acceleration_pressure_change_propagate";
   function Gas_Velocity_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_gas_velocity_propagate";
   function Chen_Enhancement_Factor_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_chen_enhancement_factor_propagate";
   function Chen_Suppression_Factor_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_chen_suppression_factor_propagate";
   function Cooper_Pool_Boiling_Htc_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_cooper_pool_boiling_htc_propagate";
   function Chisholm_B_Coefficient_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_chisholm_b_coefficient_propagate";
   function Chisholm_B_Gradient_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_chisholm_b_gradient_propagate";
   function Chisholm_B_Multiplier_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_chisholm_b_multiplier_propagate";
   function Chisholm_Gas_Multiplier_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_chisholm_gas_multiplier_propagate";
   function Chisholm_Liquid_Multiplier_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_chisholm_liquid_multiplier_propagate";
   function Critical_Mass_Flux_Leung_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_critical_mass_flux_leung_propagate";
   function Critical_Pressure_Ratio_Leung_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name =>
       "rm_fluidtwophase_critical_pressure_ratio_leung_propagate";
   function Critical_Slip_Ratio_Fauske_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_critical_slip_ratio_fauske_propagate";
   function Critical_Slip_Ratio_Moody_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_critical_slip_ratio_moody_propagate";
   function Fitting_Multiplier_Chisholm_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_fitting_multiplier_chisholm_propagate";
   function Fitting_Multiplier_Homogeneous_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name =>
       "rm_fluidtwophase_fitting_multiplier_homogeneous_propagate";
   function Dix_Void_Fraction_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_dix_void_fraction_propagate";
   function Drift_Flux_Void_Fraction_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_drift_flux_void_fraction_propagate";
   function Gregory_Scott_Void_Fraction_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_gregory_scott_void_fraction_propagate";
   function Drift_Flux_Quality_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_drift_flux_quality_propagate";
   function Equilibrium_Quality_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_equilibrium_quality_propagate";
   function Friction_Gradient_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_friction_gradient_propagate";
   function Gronnerud_Gradient_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_gronnerud_gradient_propagate";
   function Friedel_Multiplier_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_friedel_multiplier_propagate";

   function Gronnerud_Multiplier_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_gronnerud_multiplier_propagate";
   function Muller_Steinhagen_Heck_Gradient_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name =>
       "rm_fluidtwophase_muller_steinhagen_heck_gradient_propagate";
   function Homogeneous_Acceleration_Pressure_Change_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name =>
       "rm_fluidtwophase_homogeneous_acceleration_pressure_change_propagate";
   function Hydrostatic_Gradient_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_hydrostatic_gradient_propagate";
   function Liquid_Velocity_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_liquid_velocity_propagate";
   function Momentum_Density_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_momentum_density_propagate";
   function Void_Weighted_Density_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_void_weighted_density_propagate";
   function Lockhart_Martinelli_Gradient_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name =>
       "rm_fluidtwophase_lockhart_martinelli_gradient_propagate";
   function Martinelli_Parameter_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_martinelli_parameter_propagate";
   function Nicklin_Wilkes_Davidson_Void_Fraction_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name =>
       "rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction_propagate";
   function Rouhani_Axelsson_Void_Fraction_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name =>
       "rm_fluidtwophase_rouhani_axelsson_void_fraction_propagate";
   function Rouhani_Axelsson_2_Void_Fraction_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name =>
       "rm_fluidtwophase_rouhani_axelsson_2_void_fraction_propagate";
   function Nusselt_Vertical_Condensation_Htc_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name =>
       "rm_fluidtwophase_nusselt_vertical_condensation_htc_propagate";
   function Shah_Condensation_Htc_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_shah_condensation_htc_propagate";
   function Thom_Boiling_Superheat_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_thom_boiling_superheat_propagate";
   function Thom_Void_Fraction_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_thom_void_fraction_propagate";
   function Slip_Quality_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_slip_quality_propagate";
   function Slip_Ratio_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_slip_ratio_propagate";
   function Superficial_Gas_Velocity_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_superficial_gas_velocity_propagate";
   function Superficial_Liquid_Velocity_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_superficial_liquid_velocity_propagate";
   function Total_Superficial_Velocity_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_total_superficial_velocity_propagate";
   function Two_Phase_Froude_Number_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_two_phase_froude_number_propagate";
   function Two_Phase_Weber_Number_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_two_phase_weber_number_propagate";

   function Slip_Void_Fraction_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_slip_void_fraction_propagate";
   function Homogeneous_Void_Fraction_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_homogeneous_void_fraction_propagate";
   function Homogeneous_Density_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_homogeneous_density_propagate";
   function Mcadams_Viscosity_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_mcadams_viscosity_propagate";
   function Lockhart_Martinelli_Xtt_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_lockhart_martinelli_xtt_propagate";

   --  Weak: a program that never calls a measured overload links without the
   --  capi library.
   pragma Weak_External (Zivi_C);
   pragma Weak_External (Chisholm_C);
   pragma Weak_External (Smith_C);
   pragma Weak_External (Armand_C);
   pragma Weak_External (Lockhart_C);
   pragma Weak_External (Fauske_C);
   pragma Weak_External (Huq_Loth_C);
   pragma Weak_External (Baroczy_C);
   pragma Weak_External (Acceleration_Pressure_Change_C);
   pragma Weak_External (Gas_Velocity_C);
   pragma Weak_External (Chen_Enhancement_Factor_C);
   pragma Weak_External (Chen_Suppression_Factor_C);
   pragma Weak_External (Cooper_Pool_Boiling_Htc_C);
   pragma Weak_External (Chisholm_B_Coefficient_C);
   pragma Weak_External (Chisholm_B_Gradient_C);
   pragma Weak_External (Chisholm_B_Multiplier_C);
   pragma Weak_External (Chisholm_Gas_Multiplier_C);
   pragma Weak_External (Chisholm_Liquid_Multiplier_C);
   pragma Weak_External (Critical_Mass_Flux_Leung_C);
   pragma Weak_External (Critical_Pressure_Ratio_Leung_C);
   pragma Weak_External (Critical_Slip_Ratio_Fauske_C);
   pragma Weak_External (Critical_Slip_Ratio_Moody_C);
   pragma Weak_External (Fitting_Multiplier_Chisholm_C);
   pragma Weak_External (Fitting_Multiplier_Homogeneous_C);
   pragma Weak_External (Dix_Void_Fraction_C);
   pragma Weak_External (Drift_Flux_Void_Fraction_C);
   pragma Weak_External (Gregory_Scott_Void_Fraction_C);
   pragma Weak_External (Drift_Flux_Quality_C);
   pragma Weak_External (Equilibrium_Quality_C);
   pragma Weak_External (Friction_Gradient_C);
   pragma Weak_External (Gronnerud_Gradient_C);
   pragma Weak_External (Friedel_Multiplier_C);
   pragma Weak_External (Gronnerud_Multiplier_C);
   pragma Weak_External (Muller_Steinhagen_Heck_Gradient_C);
   pragma Weak_External (Homogeneous_Acceleration_Pressure_Change_C);
   pragma Weak_External (Hydrostatic_Gradient_C);
   pragma Weak_External (Liquid_Velocity_C);
   pragma Weak_External (Momentum_Density_C);
   pragma Weak_External (Void_Weighted_Density_C);
   pragma Weak_External (Lockhart_Martinelli_Gradient_C);
   pragma Weak_External (Martinelli_Parameter_C);
   pragma Weak_External (Nicklin_Wilkes_Davidson_Void_Fraction_C);
   pragma Weak_External (Rouhani_Axelsson_Void_Fraction_C);
   pragma Weak_External (Rouhani_Axelsson_2_Void_Fraction_C);
   pragma Weak_External (Nusselt_Vertical_Condensation_Htc_C);
   pragma Weak_External (Shah_Condensation_Htc_C);
   pragma Weak_External (Thom_Boiling_Superheat_C);
   pragma Weak_External (Thom_Void_Fraction_C);
   pragma Weak_External (Slip_Quality_C);
   pragma Weak_External (Slip_Ratio_C);
   pragma Weak_External (Superficial_Gas_Velocity_C);
   pragma Weak_External (Superficial_Liquid_Velocity_C);
   pragma Weak_External (Total_Superficial_Velocity_C);
   pragma Weak_External (Two_Phase_Froude_Number_C);
   pragma Weak_External (Two_Phase_Weber_Number_C);
   pragma Weak_External (Slip_Void_Fraction_C);
   pragma Weak_External (Homogeneous_Void_Fraction_C);
   pragma Weak_External (Homogeneous_Density_C);
   pragma Weak_External (Mcadams_Viscosity_C);
   pragma Weak_External (Lockhart_Martinelli_Xtt_C);

   function Call_C_Part_4
     (Fn : Function_Id; V, S, C, O_V, O_S, O_N, O_G, D : System.Address)
      return C_Int
   is (case Fn is
         when Shah_Condensation_Htc                    =>
           Shah_Condensation_Htc_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Thom_Boiling_Superheat                   =>
           Thom_Boiling_Superheat_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Thom_Void_Fraction                       =>
           Thom_Void_Fraction_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Slip_Quality                             =>
           Slip_Quality_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Slip_Ratio                               =>
           Slip_Ratio_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Superficial_Gas_Velocity                 =>
           Superficial_Gas_Velocity_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Superficial_Liquid_Velocity              =>
           Superficial_Liquid_Velocity_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Total_Superficial_Velocity               =>
           Total_Superficial_Velocity_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Two_Phase_Froude_Number                  =>
           Two_Phase_Froude_Number_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Two_Phase_Weber_Number                   =>
           Two_Phase_Weber_Number_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Slip_Void_Fraction                       =>
           Slip_Void_Fraction_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Homogeneous_Void_Fraction                =>
           Homogeneous_Void_Fraction_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Homogeneous_Density                      =>
           Homogeneous_Density_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Mcadams_Viscosity                        =>
           Mcadams_Viscosity_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when others =>
           Lockhart_Martinelli_Xtt_C (V, S, C, O_V, O_S, O_N, O_G, D));

   function Call_C_Part_3
     (Fn : Function_Id; V, S, C, O_V, O_S, O_N, O_G, D : System.Address)
      return C_Int
   is (case Fn is
         when Gronnerud_Gradient                       =>
           Gronnerud_Gradient_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Friedel_Multiplier                       =>
           Friedel_Multiplier_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Gronnerud_Multiplier                     =>
           Gronnerud_Multiplier_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Muller_Steinhagen_Heck_Gradient          =>
           Muller_Steinhagen_Heck_Gradient_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Homogeneous_Acceleration_Pressure_Change =>
           Homogeneous_Acceleration_Pressure_Change_C
             (V, S, C, O_V, O_S, O_N, O_G, D),
         when Hydrostatic_Gradient                     =>
           Hydrostatic_Gradient_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Liquid_Velocity                          =>
           Liquid_Velocity_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Momentum_Density                         =>
           Momentum_Density_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Void_Weighted_Density                    =>
           Void_Weighted_Density_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Lockhart_Martinelli_Gradient             =>
           Lockhart_Martinelli_Gradient_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Martinelli_Parameter                     =>
           Martinelli_Parameter_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Nicklin_Wilkes_Davidson_Void_Fraction    =>
           Nicklin_Wilkes_Davidson_Void_Fraction_C
             (V, S, C, O_V, O_S, O_N, O_G, D),
         when Rouhani_Axelsson_Void_Fraction           =>
           Rouhani_Axelsson_Void_Fraction_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Rouhani_Axelsson_2_Void_Fraction         =>
           Rouhani_Axelsson_2_Void_Fraction_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Nusselt_Vertical_Condensation_Htc        =>
           Nusselt_Vertical_Condensation_Htc_C
             (V, S, C, O_V, O_S, O_N, O_G, D),,
         when others =>
           Call_C_Part_4 (Fn, V, S, C, O_V, O_S, O_N, O_G, D));

   function Call_C_Part_2
     (Fn : Function_Id; V, S, C, O_V, O_S, O_N, O_G, D : System.Address)
      return C_Int
   is (case Fn is
         when Chisholm_B_Multiplier                    =>
           Chisholm_B_Multiplier_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Chisholm_Gas_Multiplier                  =>
           Chisholm_Gas_Multiplier_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Chisholm_Liquid_Multiplier               =>
           Chisholm_Liquid_Multiplier_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Critical_Mass_Flux_Leung                 =>
           Critical_Mass_Flux_Leung_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Critical_Pressure_Ratio_Leung            =>
           Critical_Pressure_Ratio_Leung_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Critical_Slip_Ratio_Fauske               =>
           Critical_Slip_Ratio_Fauske_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Critical_Slip_Ratio_Moody                =>
           Critical_Slip_Ratio_Moody_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Fitting_Multiplier_Chisholm              =>
           Fitting_Multiplier_Chisholm_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Fitting_Multiplier_Homogeneous           =>
           Fitting_Multiplier_Homogeneous_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Dix_Void_Fraction                        =>
           Dix_Void_Fraction_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Drift_Flux_Void_Fraction                 =>
           Drift_Flux_Void_Fraction_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Gregory_Scott_Void_Fraction              =>
           Gregory_Scott_Void_Fraction_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Drift_Flux_Quality                       =>
           Drift_Flux_Quality_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Equilibrium_Quality                      =>
           Equilibrium_Quality_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Friction_Gradient                        =>
           Friction_Gradient_C (V, S, C, O_V, O_S, O_N, O_G, D),,
         when others =>
           Call_C_Part_3 (Fn, V, S, C, O_V, O_S, O_N, O_G, D));

   function Call_C_Part_1
     (Fn : Function_Id; V, S, C, O_V, O_S, O_N, O_G, D : System.Address)
      return C_Int
   is (case Fn is
         when Zivi_Void_Fraction                       =>
           Zivi_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Chisholm_Void_Fraction                   =>
           Chisholm_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Smith_Void_Fraction                      =>
           Smith_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Armand_Void_Fraction                     =>
           Armand_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Lockhart_Martinelli_Void_Fraction        =>
           Lockhart_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Fauske_Void_Fraction                     =>
           Fauske_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Huq_Loth_Void_Fraction                   =>
           Huq_Loth_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Baroczy_Void_Fraction                    =>
           Baroczy_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Acceleration_Pressure_Change             =>
           Acceleration_Pressure_Change_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Gas_Velocity                             =>
           Gas_Velocity_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Chen_Enhancement_Factor                  =>
           Chen_Enhancement_Factor_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Chen_Suppression_Factor                  =>
           Chen_Suppression_Factor_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Cooper_Pool_Boiling_Htc                  =>
           Cooper_Pool_Boiling_Htc_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Chisholm_B_Coefficient                   =>
           Chisholm_B_Coefficient_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Chisholm_B_Gradient                      =>
           Chisholm_B_Gradient_C (V, S, C, O_V, O_S, O_N, O_G, D),,
         when others =>
           Call_C_Part_2 (Fn, V, S, C, O_V, O_S, O_N, O_G, D));

   function Call_C
     (Fn : Function_Id; V, S, C, O_V, O_S, O_N, O_G, D : System.Address)
      return C_Int
   is (Call_C_Part_1 (Fn, V, S, C, O_V, O_S, O_N, O_G, D));

   function Propagate
     (Fn          : Function_Id;
      Inputs      : Measured_Array;
      Correlation : Correlation_Matrix;
      Names       : Name_List) return Outcome
   is
      N        : constant Natural := Inputs'Length;
      Values   : Gradient_Vector (1 .. N) := [others => 0.0];
      Devs     : Gradient_Vector (1 .. N) := [others => 0.0];
      Matrix   : Gradient_Vector (1 .. N * N) := [others => 0.0];
      Grad     : Gradient_Vector (1 .. N) := [others => 0.0];
      Out_Val  : aliased Long_Float := 0.0;
      Out_Dev  : aliased Long_Float := 0.0;
      Out_Note : aliased C_Int := 0;
      Detail   : aliased C_Detail :=
        (Code           => 0,
         Set            => 0,
         Expected       => 0,
         Found          => 0,
         Index          => 0,
         Expected_Value => 0.0,
         Found_Value    => 0.0,
         Field          => [others => Interfaces.C.nul],
         Reason         => [others => Interfaces.C.nul]);
      Corr_Ptr : System.Address := System.Null_Address;
      Status   : C_Int;
      Kind     : Natural;
   begin
      if Names'Length /= N then
         return
           (Success => False,
            N       => N,
            Failure => Invalid_Input_Error ("names", "wrong length"));
      end if;
      for I in 1 .. N loop
         Values (I) := Inputs (Inputs'First + I - 1).Value;
         Devs (I) := Inputs (Inputs'First + I - 1).Std_Dev;
      end loop;
      if Correlation'Length (1) /= 0 or else Correlation'Length (2) /= 0 then
         if Correlation'Length (1) /= N or else Correlation'Length (2) /= N
         then
            return
              (Success => False,
               N       => N,
               Failure => Invalid_Input_Error ("corr", "wrong size"));
         end if;
         for R in 1 .. N loop
            for C in 1 .. N loop
               Matrix ((R - 1) * N + C) :=
                 Correlation
                   (Correlation'First (1) + R - 1,
                    Correlation'First (2) + C - 1);
            end loop;
         end loop;
         Corr_Ptr := Matrix (1)'Address;
      end if;
      Status :=
        Call_C
          (Fn,
           Values (1)'Address,
           Devs (1)'Address,
           Corr_Ptr,
           Out_Val'Address,
           Out_Dev'Address,
           Out_Note'Address,
           Grad (1)'Address,
           Detail'Address);
      if Status = 0 then
         Kind := Natural (Out_Note) mod 256;
         return
           (Success => True,
            N       => N,
            Data    =>
              (N              => N,
               Stored_Value   => Out_Val,
               Stored_Std_Dev => Out_Dev,
               Stored_Note    =>
                 (Kind  =>
                    (case Kind is
                       when 1      => Near_Limit,
                       when 2      => Unavailable,
                       when others => No_Note),
                  Input => Natural (Out_Note) / 256),
               Stored_Grad    => Grad));
      elsif Status = Status_Unavailable then
         return
           (Success => False,
            N       => N,
            Failure => No_Value_Error (Clip (To_Ada (Detail.Reason))));
      elsif Status = Status_Invalid_Input then
         return
           (Success => False,
            N       => N,
            Failure =>
              Invalid_Input_Error
                (Clip (To_Ada (Detail.Field)), Clip (To_Ada (Detail.Reason))));
      else
         return
           (Success => False,
            N       => N,
            Failure => No_Value_Error (Clip (To_Ada (Detail.Reason))));
      end if;
   end Propagate;

end Ricemath_Fluid_Twophase.Measured;
