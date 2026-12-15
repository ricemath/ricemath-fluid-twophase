with Ada.Containers.Indefinite_Hashed_Maps, Ada.Strings.Hash;
with Fixture_Reader, Ricemath_Fluid_Twophase;
--  SPARK_Mode is Off: replay compares floating-point values.
package Fixture_Replay with SPARK_Mode => Off is
   type Last_Value is record
      Y, Bound : Long_Float;
   end record;
   package Last_Maps is new Ada.Containers.Indefinite_Hashed_Maps
     (String, Last_Value, Ada.Strings.Hash, "=");
   subtype State is Last_Maps.Map;
   function Check_Error
     (T : Fixture_Reader.Table; Row : Positive;
      Got : Ricemath_Fluid_Twophase.Error) return String;
   function Check_Value
     (T : Fixture_Reader.Table; Row : Positive;
      Y, Eps : Long_Float; S : in out State) return String;
end Fixture_Replay;
