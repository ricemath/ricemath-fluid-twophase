--  Tests of the fixture reader, the replay helper and the float helpers.

with AUnit.Test_Cases;

--  SPARK_Mode is Off: tests exercise floating-point operations.
package Part2_Tests with SPARK_Mode => Off is

   type Part2_Case is new AUnit.Test_Cases.Test_Case with null record;

   overriding procedure Register_Tests (T : in out Part2_Case);
   overriding function Name (T : Part2_Case) return AUnit.Message_String;

end Part2_Tests;
