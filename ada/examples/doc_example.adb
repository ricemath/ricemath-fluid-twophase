with Ada.Long_Float_Text_IO;
with Ada.Text_IO;
with Ricemath_Fluid_Twophase;
with Ricemath_Fluid_Twophase.Basic;
with Ricemath_Fluid_Twophase.Void_Slip;

procedure Doc_Example is
   package RF renames Ricemath_Fluid_Twophase;
   package Props is new RF.Phases (Long_Float);
   package Basic is new RF.Basic (Long_Float, Props);
   package Slip is new RF.Void_Slip (Long_Float, Props);

   function Format (V : Long_Float) return String is
      Buffer : String (1 .. 24);
   begin
      Ada.Long_Float_Text_IO.Put (To => Buffer, Item => V, Aft => 6, Exp => 0);
      for I in Buffer'Range loop
         if Buffer (I) /= ' ' then
            return Buffer (I .. Buffer'Last);
         end if;
      end loop;
      return Buffer;
   end Format;

   procedure Report
     (Label : String; Ok : Boolean; Value : Long_Float; Fault : RF.Error) is
   begin
      if Ok then
         Ada.Text_IO.Put_Line (Label & " = " & Format (Value));
      else
         Ada.Text_IO.Put_Line (Label & " failed: " & RF.Message (Fault));
      end if;
   end Report;

   Water : constant Props.Phases_Result :=
     Props.New_Phases (998.0, 1.2, 1.0E-3, 1.8E-5);
   Bad   : constant Props.Phases_Result :=
     Props.New_Phases (1.2, 998.0, 1.0E-3, 1.8E-5);
begin
   if not Water.Success then
      Ada.Text_IO.Put_Line (RF.Message (Water.Fault));
      return;
   end if;
   declare
      Ph    : constant Props.Phases := Water.Value;
      Homog : constant Basic.Result := Basic.Homogeneous_Void_Fraction (0.1, Ph);
      Zivi  : constant Slip.Result := Slip.Zivi_Void_Fraction (0.1, Ph);
      Visc  : constant Basic.Result := Basic.Mcadams_Viscosity (0.1, Ph);
      Over  : constant Basic.Result := Basic.Homogeneous_Void_Fraction (1.5, Ph);
      None  : constant RF.Error := RF.No_Value_Error ("no result");
   begin
      Report ("homogeneous void fraction", Homog.Success,
              (if Homog.Success then Homog.Value else 0.0),
              (if Homog.Success then None else Homog.Fault));
      Report ("Zivi void fraction", Zivi.Success,
              (if Zivi.Success then Zivi.Value else 0.0),
              (if Zivi.Success then None else Zivi.Fault));
      Report ("McAdams viscosity", Visc.Success,
              (if Visc.Success then Visc.Value else 0.0),
              (if Visc.Success then None else Visc.Fault));
      Report ("quality 1.5", Over.Success,
              (if Over.Success then Over.Value else 0.0),
              (if Over.Success then None else Over.Fault));
   end;
   if not Bad.Success then
      Ada.Text_IO.Put_Line ("phases failed: " & RF.Message (Bad.Fault));
   end if;
end Doc_Example;
