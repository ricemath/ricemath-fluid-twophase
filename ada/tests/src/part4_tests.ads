with AUnit.Test_Cases;
--  SPARK_Mode is Off: tests exercise floating-point operations.
package Part4_Tests with SPARK_Mode => Off is
   type Part4_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Part4_Case);
   overriding function Name (T : Part4_Case) return AUnit.Message_String;
end Part4_Tests;
