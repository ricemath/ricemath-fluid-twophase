--  Numbers with an uncertainty. SPARK_Mode is Off: the C library does the
--  propagation (the _propagate exports of the capi crate).
--  Plain calls do not change: a plain function never uses this package.

package Ricemath_Fluid_Twophase.Measured
  with SPARK_Mode => Off
is

   type C_Int is new Integer;

   --  A value and its standard deviation, in the unit of the value.
   type Measured is record
      Value   : Long_Float := 0.0;
      Std_Dev : Long_Float := 0.0;
   end record;

   --  An exact input: standard deviation zero.
   function Exact (Value : Long_Float) return Measured
   is (Value => Value, Std_Dev => 0.0);

   type Measured_Array is array (Positive range <>) of Measured;
   type Gradient_Vector is array (Positive range <>) of Long_Float;

   --  Row-major N x N correlation. An empty matrix (1 .. 0) means identity.
   type Correlation_Matrix is
     array (Positive range <>, Positive range <>) of Long_Float;
   No_Correlation : constant Correlation_Matrix (1 .. 0, 1 .. 0) :=
     [others => [others => 0.0]];

   --  Measured phases: the four properties of Phases, each with a deviation.
   type Measured_Phases is record
      Rho_Liquid : Measured;
      Rho_Gas    : Measured;
      Mu_Liquid  : Measured;
      Mu_Gas     : Measured;
   end record;

   type Note_Kind is (No_Note, Near_Limit, Unavailable);

   --  Input = 0: a seam with no named input. Else the position of the input.
   type Note is record
      Kind  : Note_Kind := No_Note;
      Input : Natural := 0;
   end record;

   --  Raised when the value of an unavailable output is read.
   Unavailable_Value : exception;

   --  One output. Value and Std_Dev raise Unavailable_Value when the
   --  note kind is Unavailable.
   type Measured_Result (N : Natural) is private;

   function Value (R : Measured_Result) return Long_Float;
   function Std_Dev (R : Measured_Result) return Long_Float;
   function Gradient (R : Measured_Result) return Gradient_Vector;
   function Note_Of (R : Measured_Result) return Note;
   function Is_Available (R : Measured_Result) return Boolean;

   --  Names of the inputs, for the text of a note.
   type Name_List is array (Positive range <>) of access constant String;

   --  The text of a note, for example "near_limit: x" or "unavailable".
   function Note_Text (N : Note; Names : Name_List) return String;

   --  "value +/- std_dev" and the note, if any.
   function Image (R : Measured_Result; Names : Name_List) return String;

   --  Result of a measured call: the output, or the error of the plain call.
   type Outcome
     (Success : Boolean;
      N       : Natural)
   is record
      case Success is
         when True =>
            Data : Measured_Result (N);

         when False =>
            Failure : Error;
      end case;
   end record;

   --  The C _propagate exports used by the Ada overloads.
   type Function_Id is
     (Zivi_Void_Fraction,
      Chisholm_Void_Fraction,
      Smith_Void_Fraction,
      Armand_Void_Fraction,
      Lockhart_Martinelli_Void_Fraction,
      Fauske_Void_Fraction,
      Huq_Loth_Void_Fraction,
      Baroczy_Void_Fraction,
      Acceleration_Pressure_Change,
      Gas_Velocity,
      Chen_Enhancement_Factor,
      Chen_Suppression_Factor,
      Cooper_Pool_Boiling_Htc,
      Chisholm_B_Coefficient,
      Chisholm_B_Gradient,
      Chisholm_B_Multiplier,
      Chisholm_Gas_Multiplier,
      Chisholm_Liquid_Multiplier,
      Critical_Mass_Flux_Leung,
      Critical_Pressure_Ratio_Leung,
      Critical_Slip_Ratio_Fauske,
      Critical_Slip_Ratio_Moody,
      Fitting_Multiplier_Chisholm,
      Fitting_Multiplier_Homogeneous,
      Dix_Void_Fraction,
      Drift_Flux_Void_Fraction,
      Gregory_Scott_Void_Fraction,
      Drift_Flux_Quality,
      Equilibrium_Quality,
      Friction_Gradient,
      Gronnerud_Gradient,
      Friedel_Multiplier,
      Gronnerud_Multiplier,
      Muller_Steinhagen_Heck_Gradient,
      Homogeneous_Acceleration_Pressure_Change,
      Hydrostatic_Gradient,
      Liquid_Velocity,
      Momentum_Density,
      Void_Weighted_Density,
      Lockhart_Martinelli_Gradient,
      Martinelli_Parameter,
      Nicklin_Wilkes_Davidson_Void_Fraction,
      Rouhani_Axelsson_Void_Fraction,
      Rouhani_Axelsson_2_Void_Fraction,
      Nusselt_Vertical_Condensation_Htc,
      Shah_Condensation_Htc,
      Thom_Boiling_Superheat,
      Thom_Void_Fraction,
      Slip_Quality,
      Slip_Ratio,
      Superficial_Gas_Velocity,
      Superficial_Liquid_Velocity,
      Total_Superficial_Velocity,
      Two_Phase_Froude_Number,
      Two_Phase_Weber_Number,
      Slip_Void_Fraction,
      Homogeneous_Void_Fraction,
      Homogeneous_Density,
      Mcadams_Viscosity,
      Lockhart_Martinelli_Xtt);

   --  Call one C export. Names has one entry for each input.
   function Propagate
     (Fn          : Function_Id;
      Inputs      : Measured_Array;
      Correlation : Correlation_Matrix;
      Names       : Name_List) return Outcome;

private

   type Measured_Result (N : Natural) is record
      Stored_Value   : Long_Float := 0.0;
      Stored_Std_Dev : Long_Float := 0.0;
      Stored_Note    : Note;
      Stored_Grad    : Gradient_Vector (1 .. N) := [others => 0.0];
   end record;

end Ricemath_Fluid_Twophase.Measured;
