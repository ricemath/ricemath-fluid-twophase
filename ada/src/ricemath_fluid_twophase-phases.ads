--  The densities and viscosities of a liquid and its gas phase (struct Phases of src/).
--  The checks come with the function rows. SPARK_Mode is Off: float fields.
generic
   type Real is digits <>;
package Ricemath_Fluid_Twophase.Phases with SPARK_Mode => Off is

   type Phases is record
      Rho_Liquid : Real;
      Rho_Gas    : Real;
      Mu_Liquid  : Real;
      Mu_Gas     : Real;
   end record;

end Ricemath_Fluid_Twophase.Phases;
