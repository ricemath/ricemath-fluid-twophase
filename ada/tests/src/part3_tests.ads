with AUnit.Test_Cases;
--  SPARK_Mode is Off: tests exercise floating-point operations.
package Part3_Tests with SPARK_Mode => Off is
   type Part3_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Part3_Case);
   overriding function Name (T : Part3_Case) return AUnit.Message_String;
end Part3_Tests;
