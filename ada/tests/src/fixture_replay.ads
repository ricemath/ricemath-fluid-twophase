--  The comparison rules of the Rust replay (tests/common/mod.rs), for one row at a time.
--  Route O: |y - o| <= k * eps * scale. Route X: |y - x| <= bound + |x - o| where the row has x.
--  Route P (column mono, up or down): over the rows with the same arguments after the first,
--  no step against the direction larger than 2 * the larger bound of the two rows.
--  A function returns "" when the row passes, else the text of the failure.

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

   --  The last value of each monotonic group, in file order.
   type State is record
      Last : Last_Maps.Map;
   end record;

   --  The kinds of error that a function gives (src/ Error and BatchError).
   type Got_Kind is (Got_Value, Got_Invalid_Input, Got_No_Value, Got_Other);

   function Check_Value
     (T   : Fixture_Reader.Table;
      Row : Positive;
      Y   : Long_Float;
      Eps : Long_Float;
      S   : in out State) return String;

   --  The column error holds NoValue or InvalidInput:<argument>.
   function Check_Error
     (T    : Fixture_Reader.Table;
      Row  : Positive;
      Kind : Got_Kind;
      Name : String) return String;

end Fixture_Replay;
