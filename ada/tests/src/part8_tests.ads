with AUnit.Test_Cases;
--  SPARK_Mode is Off: tests read files and run the example program.
package Part8_Tests with SPARK_Mode => Off is
   type Part8_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Part8_Case);
   overriding function Name (T : Part8_Case) return AUnit.Message_String;
end Part8_Tests;
