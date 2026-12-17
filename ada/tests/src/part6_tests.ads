with AUnit.Test_Cases;
--  SPARK_Mode is Off: tests exercise floating-point operations.
package Part6_Tests with SPARK_Mode => Off is
   type Part6_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Part6_Case);
   overriding function Name (T : Part6_Case) return AUnit.Message_String;
end Part6_Tests;
