with Interfaces.C;
with System;

package body Ricemath_Fluid_Twophase.Measured
  with SPARK_Mode => Off
is

   use type Interfaces.C.char;
   use type Interfaces.C.size_t;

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
         when No_Note     =>
            return "";

         when Unavailable =>
            return "unavailable";

         when Near_Limit  =>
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
            Text (I) :=
              Character (Chars (Chars'First + Interfaces.C.size_t (I - 1)));
         end loop;
         return Text;
      end;
   end To_Ada;

   function Clip (S : String) return String
   is (if S'Length > Max_Text
       then S (S'First .. S'First + Max_Text - 1)
       else S);

   function Zivi_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_zivi_void_fraction_propagate";
   function Chisholm_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_chisholm_void_fraction_propagate";
   function Smith_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_smith_void_fraction_propagate";
   function Armand_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_armand_void_fraction_propagate";
   function Lockhart_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name =>
       "rm_fluidtwophase_lockhart_martinelli_void_fraction_propagate";
   function Fauske_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_fauske_void_fraction_propagate";
   function Huq_Loth_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_huq_loth_void_fraction_propagate";
   function Baroczy_C
     (V, S, C, O_V, O_S, O_N, O_G, D : System.Address) return C_Int
   with
     Import,
     Convention    => C,
     External_Name => "rm_fluidtwophase_baroczy_void_fraction_propagate";

   --  Weak: a program that never calls a measured overload links without the
   --  capi library.
   pragma Weak_External (Zivi_C);
   pragma Weak_External (Chisholm_C);
   pragma Weak_External (Smith_C);
   pragma Weak_External (Armand_C);
   pragma Weak_External (Lockhart_C);
   pragma Weak_External (Fauske_C);
   pragma Weak_External (Huq_Loth_C);
   pragma Weak_External (Baroczy_C);

   function Call_C
     (Fn : Function_Id; V, S, C, O_V, O_S, O_N, O_G, D : System.Address)
      return C_Int
   is (case Fn is
         when Zivi_Void_Fraction                =>
           Zivi_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Chisholm_Void_Fraction            =>
           Chisholm_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Smith_Void_Fraction               =>
           Smith_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Armand_Void_Fraction              =>
           Armand_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Lockhart_Martinelli_Void_Fraction =>
           Lockhart_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Fauske_Void_Fraction              =>
           Fauske_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Huq_Loth_Void_Fraction            =>
           Huq_Loth_C (V, S, C, O_V, O_S, O_N, O_G, D),
         when Baroczy_Void_Fraction             =>
           Baroczy_C (V, S, C, O_V, O_S, O_N, O_G, D));

   function Propagate
     (Fn          : Function_Id;
      Inputs      : Measured_Array;
      Correlation : Correlation_Matrix;
      Names       : Name_List) return Outcome
   is
      N        : constant Natural := Inputs'Length;
      Values   : Gradient_Vector (1 .. N) := [others => 0.0];
      Devs     : Gradient_Vector (1 .. N) := [others => 0.0];
      Matrix   : Gradient_Vector (1 .. N * N) := [others => 0.0];
      Grad     : Gradient_Vector (1 .. N) := [others => 0.0];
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
         return
           (Success => False,
            N       => N,
            Failure => Invalid_Input_Error ("names", "wrong length"));
      end if;
      for I in 1 .. N loop
         Values (I) := Inputs (Inputs'First + I - 1).Value;
         Devs (I) := Inputs (Inputs'First + I - 1).Std_Dev;
      end loop;
      if Correlation'Length (1) /= 0 or else Correlation'Length (2) /= 0 then
         if Correlation'Length (1) /= N or else Correlation'Length (2) /= N
         then
            return
              (Success => False,
               N       => N,
               Failure => Invalid_Input_Error ("corr", "wrong size"));
         end if;
         for R in 1 .. N loop
            for C in 1 .. N loop
               Matrix ((R - 1) * N + C) :=
                 Correlation
                   (Correlation'First (1) + R - 1,
                    Correlation'First (2) + C - 1);
            end loop;
         end loop;
         Corr_Ptr := Matrix (1)'Address;
      end if;
      Status :=
        Call_C
          (Fn,
           Values (1)'Address,
           Devs (1)'Address,
           Corr_Ptr,
           Out_Val'Address,
           Out_Dev'Address,
           Out_Note'Address,
           Grad (1)'Address,
           Detail'Address);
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
                       when 1      => Near_Limit,
                       when 2      => Unavailable,
                       when others => No_Note),
                  Input => Natural (Out_Note) / 256),
               Stored_Grad    => Grad));
      elsif Status = Status_Unavailable then
         return
           (Success => False,
            N       => N,
            Failure => No_Value_Error (Clip (To_Ada (Detail.Reason))));
      elsif Status = Status_Invalid_Input then
         return
           (Success => False,
            N       => N,
            Failure =>
              Invalid_Input_Error
                (Clip (To_Ada (Detail.Field)), Clip (To_Ada (Detail.Reason))));
      else
         return
           (Success => False,
            N       => N,
            Failure => No_Value_Error (Clip (To_Ada (Detail.Reason))));
      end if;
   end Propagate;

end Ricemath_Fluid_Twophase.Measured;
