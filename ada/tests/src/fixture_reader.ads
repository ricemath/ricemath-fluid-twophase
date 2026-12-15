--  Reads the tab-separated fixture files of tests/fixtures/ (the format of the Rust loader).
--  Lines that start with '#' are comments. The first other line holds the column names.

with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;

package Fixture_Reader is

   package Field_Vectors is new Ada.Containers.Indefinite_Vectors (Positive, String);
   package Row_Vectors is new Ada.Containers.Vectors
     (Positive, Field_Vectors.Vector, Field_Vectors."=");
   package Line_Vectors is new Ada.Containers.Vectors (Positive, Positive);

   --  A bad row or a bad number. The message names the line.
   Fixture_Error : exception;

   type Table is record
      Columns : Field_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
      --  The line number in the file of each row, for messages.
      Lines   : Line_Vectors.Vector;
   end record;

   --  Raises Fixture_Error "fixture line N: got A fields, want B" for a bad row.
   function Read (Path : String) return Table;

   --  The index of a column. Raises Fixture_Error when the column is absent.
   function Col (T : Table; Name : String) return Positive;

   --  A number field: nan, inf, -inf or decimal text. Raises Fixture_Error.
   function Num (Field : String) return Long_Float;

   --  A dash is an absent value.
   function Is_Absent (Field : String) return Boolean is (Field = "-");

   --  The numbers of a field that are separated by one space (the column args).
   function Numbers (Field : String) return Field_Vectors.Vector;

end Fixture_Reader;
