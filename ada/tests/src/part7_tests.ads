with AUnit.Test_Cases;
--  SPARK_Mode is Off: tests exercise floating-point operations.
package Part7_Tests with SPARK_Mode => Off is
   type Part7_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Part7_Case);
   overriding function Name (T : Part7_Case) return AUnit.Message_String;
end Part7_Tests;
