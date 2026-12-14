with Test_Cases;

package body Suite_Main is
   Result : aliased AUnit.Test_Suites.Test_Suite;
   Case_1 : aliased Test_Cases.Core_Case;

   function Suite return AUnit.Test_Suites.Access_Test_Suite is
   begin
      AUnit.Test_Suites.Add_Test (Result'Access, Case_1'Access);
      return Result'Access;
   end Suite;
end Suite_Main;
