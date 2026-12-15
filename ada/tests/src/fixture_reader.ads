--  Reads the tab-separated fixture files of tests/fixtures/ (the format of the Rust loader).
--  Lines that start with '#' are comments. The first other line holds the column names.
with Ada.Containers.Indefinite_Vectors;
with Ada.Containers.Vectors;
--  SPARK_Mode is Off: fixture numbers include IEEE nonfinite values.
package Fixture_Reader with SPARK_Mode => Off is
   package Field_Vectors is new Ada.Containers.Indefinite_Vectors (Positive, String);
   package Row_Vectors is new Ada.Containers.Vectors
     (Positive, Field_Vectors.Vector, Field_Vectors."=");
   package Line_Vectors is new Ada.Containers.Vectors (Positive, Positive);
   Fixture_Error : exception;
   type Table is record
      Columns : Field_Vectors.Vector;
      Rows    : Row_Vectors.Vector;
      Lines   : Line_Vectors.Vector;
   end record;
   function Read (Path : String) return Table;
   function Col (T : Table; Name : String) return Positive;
   function Field (T : Table; Row : Positive; Name : String) return String is
     (T.Rows (Row) (Col (T, Name)));
   function Num (Field : String) return Long_Float;
   function Is_Absent (Field : String) return Boolean is (Field = "-");
   function Field (T : Table; Row : Positive; Name : String) return String is
     (T.Rows (Row) (Col (T, Name)));
   function Numbers (Field : String) return Field_Vectors.Vector;
end Fixture_Reader;
