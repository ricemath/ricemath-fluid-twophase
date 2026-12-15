with AUnit.Test_Cases;
--  SPARK_Mode is Off: tests exercise floating-point operations.
package Part5_Tests with SPARK_Mode => Off is
   type Part5_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Part5_Case);
   overriding function Name (T : Part5_Case) return AUnit.Message_String;
end Part5_Tests;
