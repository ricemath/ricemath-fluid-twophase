with Interfaces.C;

package body Ricemath_Fluid_Twophase.Measured with SPARK_Mode => Off is

   use type System.Address;

   --  Same layout as rm_fluidtwophase_error_detail of the C header.
   type C_Detail is record
      Code           : Interfaces.C.int;
      Set            : Interfaces.C.unsigned;
      Expected       : Interfaces.Unsigned_64;
      Found          : Interfaces.Unsigned_64;
      Index          : Interfaces.Unsigned_64;
      Expected_Value : Long_Float;
      Found_Value    : Long_Float;
      Field          : Interfaces.C.char_array (0 .. 31);
      Reason         : Interfaces.C.char_array (0 .. 127);
   end record
   with Convention => C;

   Status_Invalid_Input : constant C_Int := 1;
   Status_Unavailable   : constant C_Int := 6;

   function Is_Available (R : Measured_Result) return Boolean
   is (R.Stored_Note.Kind /= Unavailable);

   function Value (R : Measured_Result) return Long_Float is
   begin
      if not Is_Available (R) then
         raise Unavailable_Value with "value is unavailable";
      end if;
      return R.Stored_Value;
   end Value;

   function Std_Dev (R : Measured_Result) return Long_Float is
   begin
      if not Is_Available (R) then
         raise Unavailable_Value with "std_dev is unavailable";
      end if;
      return R.Stored_Std_Dev;
   end Std_Dev;

   function Gradient (R : Measured_Result) return Gradient_Vector
   is (R.Stored_Grad);

   function Note_Of (R : Measured_Result) return Note
   is (R.Stored_Note);

   function Note_Text (N : Note; Names : Name_List) return String is
   begin
      case N.Kind is
         when No_Note =>
            return "";

         when Unavailable =>
            return "unavailable";

         when Near_Limit =>
            if N.Input in Names'Range then
               return "near_limit: " & Names (N.Input).all;
            else
               return "near_limit";
            end if;
      end case;
   end Note_Text;

   function Image (R : Measured_Result; Names : Name_List) return String is
      Text : constant String := Note_Text (R.Stored_Note, Names);
   begin
      if not Is_Available (R) then
         return "unavailable";
      end if;
      declare
         Core : constant String :=
           R.Stored_Value'Image & " +/-" & R.Stored_Std_Dev'Image;
      begin
         if Text = "" then
            return Core;
         else
            return Core & " (" & Text & ")";
         end if;
      end;
   end Image;

   function To_Ada (Chars : Interfaces.C.char_array) return String is
      Last : Natural := 0;
   begin
      for I in Chars'Range loop
         exit when Chars (I) = Interfaces.C.nul;
         Last := Last + 1;
      end loop;
      declare
         Text : String (1 .. Last);
      begin
         for I in 1 .. Last loop
            Text (I) := Character (Chars (Chars'First + Interfaces.C.size_t (I - 1)));
         end loop;
         return Text;
      end;
   end To_Ada;

   function Clip (S : String) return String
   is (if S'Length > Max_Text then S (S'First .. S'First + Max_Text - 1) else S);

   function Propagate
     (Fn          : C_Propagate;
      Inputs      : Measured_Array;
      Correlation : Correlation_Matrix;
      Names       : Name_List) return Outcome
   is
      N        : constant Natural := Inputs'Length;
      Values   : array (1 .. N) of aliased Long_Float;
      Devs     : array (1 .. N) of aliased Long_Float;
      Matrix   : array (1 .. N * N) of aliased Long_Float := [others => 0.0];
      Grad     : array (1 .. N) of aliased Long_Float := [others => 0.0];
      Out_Val  : aliased Long_Float := 0.0;
      Out_Dev  : aliased Long_Float := 0.0;
      Out_Note : aliased C_Int := 0;
      Detail   : aliased C_Detail :=
        (Code           => 0,
         Set            => 0,
         Expected       => 0,
         Found          => 0,
         Index          => 0,
         Expected_Value => 0.0,
         Found_Value    => 0.0,
         Field          => [others => Interfaces.C.nul],
         Reason         => [others => Interfaces.C.nul]);
      Corr_Ptr : System.Address := System.Null_Address;
      Status   : C_Int;
      Kind     : Natural;
   begin
      if Names'Length /= N then
         return (Success => False,
                 N       => N,
                 Failure => Invalid_Input_Error ("names", "wrong length"));
      end if;
      for I in 1 .. N loop
         Values (I) := Inputs (Inputs'First + I - 1).Value;
         Devs (I) := Inputs (Inputs'First + I - 1).Std_Dev;
      end loop;
      if Correlation'Length (1) /= 0 or else Correlation'Length (2) /= 0 then
         if Correlation'Length (1) /= N or else Correlation'Length (2) /= N then
            return (Success => False,
                    N       => N,
                    Failure => Invalid_Input_Error ("corr", "wrong size"));
         end if;
         for R in 1 .. N loop
            for C in 1 .. N loop
               Matrix ((R - 1) * N + C) :=
                 Correlation (Correlation'First (1) + R - 1,
                              Correlation'First (2) + C - 1);
            end loop;
         end loop;
         Corr_Ptr := Matrix (1)'Address;
      end if;
      Status :=
        Fn (Values (1)'Address, Devs (1)'Address, Corr_Ptr,
            Out_Val'Address, Out_Dev'Address, Out_Note'Address,
            Grad (1)'Address, Detail'Address);
      if Status = 0 then
         Kind := Natural (Out_Note) mod 256;
         return
           (Success => True,
            N       => N,
            Data    =>
              (N              => N,
               Stored_Value   => Out_Val,
               Stored_Std_Dev => Out_Dev,
               Stored_Note    =>
                 (Kind  =>
                    (case Kind is
                       when 1 => Near_Limit,
                       when 2 => Unavailable,
                       when others => No_Note),
                  Input => Natural (Out_Note) / 256),
               Stored_Grad    => Gradient_Vector (Grad)));
      elsif Status = Status_Unavailable then
         return (Success => False,
                 N       => N,
                 Failure =>
                   No_Value_Error (Clip (To_Ada (Detail.Reason))));
      elsif Status = Status_Invalid_Input then
         return (Success => False,
                 N       => N,
                 Failure =>
                   Invalid_Input_Error
                     (Clip (To_Ada (Detail.Field)),
                      Clip (To_Ada (Detail.Reason))));
      else
         return (Success => False,
                 N       => N,
                 Failure =>
                   No_Value_Error (Clip (To_Ada (Detail.Reason))));
      end if;
   end Propagate;

end Ricemath_Fluid_Twophase.Measured;
