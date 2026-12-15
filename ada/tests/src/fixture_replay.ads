--  The comparison rules of the Rust replay (tests/common/mod.rs), for one row at a time.
--  Route O: |y - o| <= k * eps * scale. Route X: |y - x| <= bound + |x - o| where the row has x.
--  Route P: monotonic steps (column mono) may not exceed 2 * the larger bound.
with Ada.Containers.Indefinite_Hashed_Maps;
with Ada.Strings.Hash;
with Fixture_Reader;
with Ricemath_Fluid_Twophase;
--  SPARK_Mode is Off: replay compares floating-point values.
package Fixture_Replay with SPARK_Mode => Off is
   type Last_Value is record
      Y     : Long_Float;
      Bound : Long_Float;
   end record;
   package Last_Maps is new Ada.Containers.Indefinite_Hashed_Maps
     (String, Last_Value, Ada.Strings.Hash, "=");
   type State is record
      Last : Last_Maps.Map;
   end record;
   function Check_Error
     (T : Fixture_Reader.Table; Row : Positive;
      Got : Ricemath_Fluid_Twophase.Error) return String;
   function Check_Value
     (T   : Fixture_Reader.Table;
      Row : Positive;
      Y   : Long_Float;
      Eps : Long_Float;
      S   : in out State) return String;
end Fixture_Replay;
