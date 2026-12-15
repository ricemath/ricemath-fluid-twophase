with Ada.Strings.Fixed;
package body Fixture_Replay with SPARK_Mode => Off is
   --  Replay accepts IEEE nonfinite data.
   pragma Suppress (Validity_Check);
   use Fixture_Reader;
   function At_Line (T : Table; Row : Positive) return String is
     ("fixture line" & Positive'Image (T.Lines (Row)) & ": ");
   function Check_Error
     (T : Table; Row : Positive; Got : Ricemath_Fluid_Twophase.Error) return String
   is
      use Ricemath_Fluid_Twophase;
      Want : constant String := Field (T, Row, "error");
   begin
      return (if (Want = "NoValue" and then Got.Kind = No_Value)
        or else (Got.Kind = Invalid_Input
                 and then Want = "InvalidInput:" & To_String (Got.Name))
        then "" else At_Line (T, Row) & "expected " & Want & ", got " & Message (Got));
   end Check_Error;
   function Check_Value
     (T : Table; Row : Positive; Y, Eps : Long_Float; S : in out State) return String
   is
      function F (Name : String) return String is (Field (T, Row, Name));
      function N (Name : String) return Long_Float is
        (if Is_Absent (F (Name)) then 0.0 else Num (F (Name)));
      O : constant Long_Float := N ("o");
      Bound : constant Long_Float := N ("k") * (Eps * N ("scale"));
      Mono : constant String := F ("mono");
      Args : constant String := F ("args");
      Cut : constant Natural := Ada.Strings.Fixed.Index (Args, " ");
      Key : constant String := F ("function") & ":"
        & (if Cut = 0 then "" else Args (Cut + 1 .. Args'Last));
   begin
      if not Is_Absent (F ("error")) then
         return At_Line (T, Row) & "expected " & F ("error") & ", got a value";
      elsif not (abs (Y - O) <= Bound) then
         return At_Line (T, Row) & "route O: outside tolerance";
      elsif not Is_Absent (F ("x"))
        and then not (abs (Y - N ("x")) <= Bound + abs (N ("x") - O))
      then
         return At_Line (T, Row) & "route X: outside tolerance";
      end if;
      if Mono = "up" or else Mono = "down" then
         if S.Last.Contains (Key) then
            declare
               Prev : constant Last_Value := S.Last.Element (Key);
               Step : constant Long_Float := (if Mono = "up" then Prev.Y - Y else Y - Prev.Y);
            begin
               if not (Step <= 2.0 * Long_Float'Max (Bound, Prev.Bound)) then
                  return At_Line (T, Row) & "route P: not " & Mono;
               end if;
            end;
         end if;
         S.Last.Include (Key, (Y => Y, Bound => Bound));
      end if;
      return "";
   end Check_Value;
end Fixture_Replay;
