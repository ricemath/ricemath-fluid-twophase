with AUnit.Reporter.Text;
with AUnit.Run;
with Suite_Main;

procedure Test_Runner is
   procedure Run is new AUnit.Run.Test_Runner (Suite_Main.Suite);
   Reporter : AUnit.Reporter.Text.Text_Reporter;
begin
   Run (Reporter);
end Test_Runner;
