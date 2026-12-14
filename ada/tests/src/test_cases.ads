with AUnit;
with AUnit.Test_Cases;

package Test_Cases is
   type Core_Case is new AUnit.Test_Cases.Test_Case with null record;
   overriding procedure Register_Tests (T : in out Core_Case);
   overriding function Name (T : Core_Case) return AUnit.Message_String;
end Test_Cases;
