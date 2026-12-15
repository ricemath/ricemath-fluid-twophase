with Ada.Characters.Latin_1;
with Ada.Containers;
with Ada.Text_IO;
with Ricemath_Fluid_Twophase.Float_Helpers;
package body Fixture_Reader with SPARK_Mode => Off is
   --  These tests accept IEEE NaN and infinity as floating-point data.
   pragma Suppress (Validity_Check);
   --  SPARK_Mode is Off: fixture numbers include IEEE nonfinite values.
   package H is new Ricemath_Fluid_Twophase.Float_Helpers (Long_Float);
   use type Ada.Containers.Count_Type;
   function Split (Text : String; Sep : Character) return Field_Vectors.Vector is
      Result : Field_Vectors.Vector;
      First  : Positive := Text'First;
   begin
      for I in Text'Range loop
         if Text (I) = Sep then
            Result.Append (Text (First .. I - 1));
            First := I + 1;
         end if;
      end loop;
      Result.Append (Text (First .. Text'Last));
      return Result;
   end Split;
   function Read (Path : String) return Table is
      File   : Ada.Text_IO.File_Type;
      Result : Table;
      Line_No : Natural := 0;
   begin
      Ada.Text_IO.Open (File, Ada.Text_IO.In_File, Path);
      while not Ada.Text_IO.End_Of_File (File) loop
         declare
            Text : constant String := Ada.Text_IO.Get_Line (File);
         begin
            Line_No := Line_No + 1;
            if Text'Length = 0 or else Text (Text'First) /= '#' then
               declare
                  Fields : constant Field_Vectors.Vector := Split (Text, Ada.Characters.Latin_1.HT);
               begin
                  if Result.Columns.Is_Empty then
                     Result.Columns := Fields;
                  elsif Fields.Length /= Result.Columns.Length then
                     raise Fixture_Error with "fixture line" & Line_No'Image & ": got"
                       & Fields.Length'Image & " fields, want" & Result.Columns.Length'Image;
                  else
                     Result.Rows.Append (Fields);
                     Result.Lines.Append (Line_No);
                  end if;
               end;
            end if;
         end;
      end loop;
      Ada.Text_IO.Close (File);
      if Result.Columns.Is_Empty then
         raise Fixture_Error with "fixture has no header";
      end if;
      return Result;
   exception
      when others =>
         if Ada.Text_IO.Is_Open (File) then
            Ada.Text_IO.Close (File);
         end if;
         raise;
   end Read;
   function Col (T : Table; Name : String) return Positive is
     (if T.Columns.Contains (Name) then T.Columns.Find_Index (Name)
      else raise Fixture_Error with "no column " & Name);
   function Num (Field : String) return Long_Float is
   begin
      if Field = "nan" or else Field = "NaN" then
         return H.Not_A_Number;
      elsif Field = "inf" or else Field = "+inf" then
         return H.Infinity;
      elsif Field = "-inf" then
         return -H.Infinity;
      end if;
      return Long_Float'Value (Field);
   exception
      when Constraint_Error =>
         raise Fixture_Error with "bad number """ & Field & """";
   end Num;
end Fixture_Reader;
