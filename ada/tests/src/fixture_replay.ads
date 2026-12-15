--  The comparison rules of the Rust replay (tests/common/mod.rs), for one row at a time.
--  Route O: |y - o| <= k * eps * scale. Route X: |y - x| <= bound + |x - o| where the row has x.
--  Route P (column mono, up or down): over the rows with the same arguments after the first,
--  no step against the direction larger than 2 * the larger bound of the two rows.
with Ada.Containers.Indefinite_Hashed_Maps;
with Ada.Strings.Hash;
with Fixture_Reader;
package Fixture_Replay is
   type Last_Value is record
      Y     : Long_Float;
      Bound : Long_Float;
   end record;
   package Last_Maps is new Ada.Containers.Indefinite_Hashed_Maps
     (String, Last_Value, Ada.Strings.Hash, "=");
   type State is record
      Last : Last_Maps.Map;
   end record;
   function Check_Value
     (T   : Fixture_Reader.Table;
      Row : Positive;
      Y   : Long_Float;
      Eps : Long_Float;
      S   : in out State) return String;
end Fixture_Replay;
