package body Fixture_Replay is

   use Fixture_Reader;

   function At_Line (T : Table; Row : Positive) return String is
     ("fixture line" & Positive'Image (T.Lines (Row)) & ": ");

   function Check_Value
     (T   : Fixture_Reader.Table;
      Row : Positive;
      Y   : Long_Float;
      Eps : Long_Float;
      S   : in out State) return String
   is
      R     : constant Field_Vectors.Vector := T.Rows (Row);
      O     : constant Long_Float := Num (R (Col (T, "o")));
      Bound : constant Long_Float :=
        Num (R (Col (T, "k"))) * (Eps * Num (R (Col (T, "scale"))));
      Mono  : constant String := R (Col (T, "mono"));
      Args  : constant String := R (Col (T, "args"));
      Err   : constant Long_Float := abs (Y - O);
   begin
      --  The test is written so that NaN fails, as in Rust.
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
            Cut  : Natural := 0;
         begin
            for I in Args'Range loop
               if Args (I) = ' ' then
                  Cut := I;
                  exit;
               end if;
            end loop;
            declare
               Key : constant String := (if Cut = 0 then "" else Args (Cut + 1 .. Args'Last));
               Pos : constant Last_Maps.Cursor := S.Last.Find (Key);
            begin
               if Last_Maps.Has_Element (Pos) then
                  declare
                     Prev : constant Last_Value := Last_Maps.Element (Pos);
                     Step : constant Long_Float :=
                       (if Mono = "up" then Prev.Y - Y else Y - Prev.Y);
                     Cap  : constant Long_Float := 2.0 * Long_Float'Max (Bound, Prev.Bound);
                  begin
                     if not (Step <= Cap) then
                        return At_Line (T, Row) & "route P: not " & Mono & ":"
                          & Prev.Y'Image & " then" & Y'Image;
                     end if;
                  end;
               end if;
               S.Last.Include (Key, (Y => Y, Bound => Bound));
            end;
         end;
      end if;
      return "";
   end Check_Value;

   function Check_Error
     (T    : Fixture_Reader.Table;
      Row  : Positive;
      Kind : Got_Kind;
      Name : String) return String
   is
      Want : constant String := T.Rows (Row) (Col (T, "error"));
      Ok   : constant Boolean :=
        (if Want = "NoValue" then Kind = Got_No_Value
         elsif Want'Length > 13 and then Want (Want'First .. Want'First + 12) = "InvalidInput:"
         then Kind = Got_Invalid_Input
           and then Name = Want (Want'First + 13 .. Want'Last)
         else False);
   begin
      return (if Ok then "" else At_Line (T, Row) & "expected " & Want & ", got " & Kind'Image);
   end Check_Error;

end Fixture_Replay;
