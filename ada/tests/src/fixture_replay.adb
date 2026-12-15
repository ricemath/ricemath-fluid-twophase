with Ada.Strings.Fixed;
package body Fixture_Replay with SPARK_Mode => Off is
   --  These tests accept IEEE NaN and infinity as floating-point data.
   pragma Suppress (Validity_Check);
   use Fixture_Reader;
   function At_Line (T : Table; Row : Positive) return String is
     ("fixture line" & Positive'Image (T.Lines (Row)) & ": ");
   function Check_Error
     (T : Table; Row : Positive;
      Got : Ricemath_Fluid_Twophase.Error) return String
   is
      use Ricemath_Fluid_Twophase;
      Want : constant String := T.Rows (Row) (Col (T, "error"));
   begin
      if (Want = "NoValue" and then Got.Kind = No_Value)
        or else (Got.Kind = Invalid_Input
                 and then Want = "InvalidInput:" & To_String (Got.Name))
      then
         return "";
      end if;
      return At_Line (T, Row) & "expected " & Want & ", got " & Message (Got);
   end Check_Error;
   function Check_Value
     (T   : Fixture_Reader.Table;
      Row : Positive;
      Y   : Long_Float;
      Eps : Long_Float;
      S   : in out State) return String
   is
      R     : constant Field_Vectors.Vector := T.Rows (Row);
      O     : constant Long_Float :=
        (if Is_Absent (R (Col (T, "o"))) then 0.0 else Num (R (Col (T, "o"))));
      Bound : constant Long_Float :=
        (if Is_Absent (R (Col (T, "k"))) then 0.0 else
         Num (R (Col (T, "k"))) * (Eps * Num (R (Col (T, "scale")))));
      Mono  : constant String := R (Col (T, "mono"));
      Args  : constant String := R (Col (T, "args"));
      Err   : constant Long_Float := abs (Y - O);
   begin
      if not Is_Absent (R (Col (T, "error"))) then
         return At_Line (T, Row) & "expected " & R (Col (T, "error")) & ", got a value";
      end if;
      if not (Err <= Bound) then
         return At_Line (T, Row) & "route O: got" & Y'Image & ", oracle" & O'Image
           & ", error" & Err'Image & ", bound" & Bound'Image;
      end if;
      if not Is_Absent (R (Col (T, "x"))) then
         declare
            X : constant Long_Float := Num (R (Col (T, "x")));
         begin
            if not (abs (Y - X) <= Bound + abs (X - O)) then
               return At_Line (T, Row) & "route X: got" & Y'Image & ", route X" & X'Image;
            end if;
         end;
      end if;
      if Mono = "up" or else Mono = "down" then
         declare
            Cut : constant Natural := Ada.Strings.Fixed.Index (Args, " ");
            Key : constant String := R (Col (T, "function")) & ":"
              & (if Cut = 0 then "" else Args (Cut + 1 .. Args'Last));
            Pos : constant Last_Maps.Cursor := S.Last.Find (Key);
         begin
            if Last_Maps.Has_Element (Pos) then
               declare
                  Prev : constant Last_Value := Last_Maps.Element (Pos);
                  Step : constant Long_Float :=
                    (if Mono = "up" then Prev.Y - Y else Y - Prev.Y);
               begin
                  if not (Step <= 2.0 * Long_Float'Max (Bound, Prev.Bound)) then
                     return At_Line (T, Row) & "route P: not " & Mono;
                  end if;
               end;
            end if;
            S.Last.Include (Key, (Y => Y, Bound => Bound));
         end;
      end if;
      return "";
   end Check_Value;
end Fixture_Replay;
