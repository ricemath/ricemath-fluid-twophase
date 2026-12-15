pragma Warnings (Off);
pragma Ada_95;
pragma Source_File_Name (ada_main, Spec_File_Name => "b__test_runner.ads");
pragma Source_File_Name (ada_main, Body_File_Name => "b__test_runner.adb");
pragma Suppress (Overflow_Check);
with Ada.Exceptions;

package body ada_main is

   E073 : Short_Integer; pragma Import (Ada, E073, "system__os_lib_E");
   E011 : Short_Integer; pragma Import (Ada, E011, "ada__exceptions_E");
   E015 : Short_Integer; pragma Import (Ada, E015, "system__soft_links_E");
   E024 : Short_Integer; pragma Import (Ada, E024, "system__exception_table_E");
   E040 : Short_Integer; pragma Import (Ada, E040, "ada__containers_E");
   E068 : Short_Integer; pragma Import (Ada, E068, "ada__io_exceptions_E");
   E031 : Short_Integer; pragma Import (Ada, E031, "ada__numerics_E");
   E055 : Short_Integer; pragma Import (Ada, E055, "ada__strings_E");
   E057 : Short_Integer; pragma Import (Ada, E057, "ada__strings__maps_E");
   E060 : Short_Integer; pragma Import (Ada, E060, "ada__strings__maps__constants_E");
   E045 : Short_Integer; pragma Import (Ada, E045, "interfaces__c_E");
   E025 : Short_Integer; pragma Import (Ada, E025, "system__exceptions_E");
   E084 : Short_Integer; pragma Import (Ada, E084, "system__object_reader_E");
   E050 : Short_Integer; pragma Import (Ada, E050, "system__dwarf_lines_E");
   E017 : Short_Integer; pragma Import (Ada, E017, "system__soft_links__initialize_E");
   E039 : Short_Integer; pragma Import (Ada, E039, "system__traceback__symbolic_E");
   E254 : Short_Integer; pragma Import (Ada, E254, "ada__assertions_E");
   E110 : Short_Integer; pragma Import (Ada, E110, "ada__strings__utf_encoding_E");
   E118 : Short_Integer; pragma Import (Ada, E118, "ada__tags_E");
   E108 : Short_Integer; pragma Import (Ada, E108, "ada__strings__text_buffers_E");
   E191 : Short_Integer; pragma Import (Ada, E191, "gnat_E");
   E126 : Short_Integer; pragma Import (Ada, E126, "ada__streams_E");
   E138 : Short_Integer; pragma Import (Ada, E138, "system__file_control_block_E");
   E137 : Short_Integer; pragma Import (Ada, E137, "system__finalization_root_E");
   E135 : Short_Integer; pragma Import (Ada, E135, "ada__finalization_E");
   E134 : Short_Integer; pragma Import (Ada, E134, "system__file_io_E");
   E186 : Short_Integer; pragma Import (Ada, E186, "system__storage_pools_E");
   E184 : Short_Integer; pragma Import (Ada, E184, "system__finalization_masters_E");
   E261 : Short_Integer; pragma Import (Ada, E261, "system__storage_pools__subpools_E");
   E235 : Short_Integer; pragma Import (Ada, E235, "ada__strings__unbounded_E");
   E159 : Short_Integer; pragma Import (Ada, E159, "ada__calendar_E");
   E124 : Short_Integer; pragma Import (Ada, E124, "ada__text_io_E");
   E188 : Short_Integer; pragma Import (Ada, E188, "system__pool_global_E");
   E242 : Short_Integer; pragma Import (Ada, E242, "system__regexp_E");
   E225 : Short_Integer; pragma Import (Ada, E225, "ada__directories_E");
   E140 : Short_Integer; pragma Import (Ada, E140, "aunit_E");
   E142 : Short_Integer; pragma Import (Ada, E142, "aunit__memory_E");
   E149 : Short_Integer; pragma Import (Ada, E149, "aunit__memory__utils_E");
   E146 : Short_Integer; pragma Import (Ada, E146, "ada_containers__aunit_lists_E");
   E182 : Short_Integer; pragma Import (Ada, E182, "aunit__tests_E");
   E153 : Short_Integer; pragma Import (Ada, E153, "aunit__time_measure_E");
   E151 : Short_Integer; pragma Import (Ada, E151, "aunit__test_results_E");
   E144 : Short_Integer; pragma Import (Ada, E144, "aunit__assertions_E");
   E197 : Short_Integer; pragma Import (Ada, E197, "aunit__test_filters_E");
   E199 : Short_Integer; pragma Import (Ada, E199, "aunit__simple_test_cases_E");
   E194 : Short_Integer; pragma Import (Ada, E194, "aunit__reporter_E");
   E211 : Short_Integer; pragma Import (Ada, E211, "aunit__reporter__text_E");
   E221 : Short_Integer; pragma Import (Ada, E221, "aunit__test_cases_E");
   E219 : Short_Integer; pragma Import (Ada, E219, "aunit__test_suites_E");
   E217 : Short_Integer; pragma Import (Ada, E217, "aunit__run_E");
   E246 : Short_Integer; pragma Import (Ada, E246, "ricemath_fluid_twophase_E");
   E248 : Short_Integer; pragma Import (Ada, E248, "ricemath_fluid_twophase__checks_E");
   E250 : Short_Integer; pragma Import (Ada, E250, "ricemath_fluid_twophase__float_helpers_E");
   E244 : Short_Integer; pragma Import (Ada, E244, "fixture_reader_E");
   E267 : Short_Integer; pragma Import (Ada, E267, "fixture_replay_E");
   E223 : Short_Integer; pragma Import (Ada, E223, "part2_tests_E");
   E281 : Short_Integer; pragma Import (Ada, E281, "ricemath_fluid_twophase__basic_E");
   E279 : Short_Integer; pragma Import (Ada, E279, "part3_tests_E");
   E285 : Short_Integer; pragma Import (Ada, E285, "ricemath_fluid_twophase__chisholm_E");
   E283 : Short_Integer; pragma Import (Ada, E283, "part4_tests_E");
   E289 : Short_Integer; pragma Import (Ada, E289, "ricemath_fluid_twophase__flow_E");
   E291 : Short_Integer; pragma Import (Ada, E291, "ricemath_fluid_twophase__friedel_E");
   E287 : Short_Integer; pragma Import (Ada, E287, "part5_tests_E");

   Sec_Default_Sized_Stacks : array (1 .. 1) of aliased System.Secondary_Stack.SS_Stack (System.Parameters.Runtime_Default_Sec_Stack_Size);

   Local_Priority_Specific_Dispatching : constant String := "";
   Local_Interrupt_States : constant String := "";

   Is_Elaborated : Boolean := False;

   procedure finalize_library is
   begin
      E287 := E287 - 1;
      declare
         procedure F1;
         pragma Import (Ada, F1, "part5_tests__finalize_spec");
      begin
         F1;
      end;
      E283 := E283 - 1;
      declare
         procedure F2;
         pragma Import (Ada, F2, "part4_tests__finalize_spec");
      begin
         F2;
      end;
      E279 := E279 - 1;
      declare
         procedure F3;
         pragma Import (Ada, F3, "part3_tests__finalize_spec");
      begin
         F3;
      end;
      E223 := E223 - 1;
      declare
         procedure F4;
         pragma Import (Ada, F4, "part2_tests__finalize_spec");
      begin
         F4;
      end;
      E267 := E267 - 1;
      declare
         procedure F5;
         pragma Import (Ada, F5, "fixture_replay__finalize_spec");
      begin
         F5;
      end;
      E244 := E244 - 1;
      declare
         procedure F6;
         pragma Import (Ada, F6, "fixture_reader__finalize_spec");
      begin
         F6;
      end;
      E219 := E219 - 1;
      declare
         procedure F7;
         pragma Import (Ada, F7, "aunit__test_suites__finalize_spec");
      begin
         F7;
      end;
      E221 := E221 - 1;
      declare
         procedure F8;
         pragma Import (Ada, F8, "aunit__test_cases__finalize_spec");
      begin
         F8;
      end;
      E211 := E211 - 1;
      declare
         procedure F9;
         pragma Import (Ada, F9, "aunit__reporter__text__finalize_spec");
      begin
         F9;
      end;
      E197 := E197 - 1;
      E199 := E199 - 1;
      declare
         procedure F10;
         pragma Import (Ada, F10, "aunit__simple_test_cases__finalize_spec");
      begin
         F10;
      end;
      declare
         procedure F11;
         pragma Import (Ada, F11, "aunit__test_filters__finalize_spec");
      begin
         F11;
      end;
      E144 := E144 - 1;
      declare
         procedure F12;
         pragma Import (Ada, F12, "aunit__assertions__finalize_spec");
      begin
         F12;
      end;
      E151 := E151 - 1;
      declare
         procedure F13;
         pragma Import (Ada, F13, "aunit__test_results__finalize_spec");
      begin
         F13;
      end;
      declare
         procedure F14;
         pragma Import (Ada, F14, "aunit__tests__finalize_spec");
      begin
         E182 := E182 - 1;
         F14;
      end;
      declare
         procedure F15;
         pragma Import (Ada, F15, "ada__directories__finalize_body");
      begin
         E225 := E225 - 1;
         F15;
      end;
      declare
         procedure F16;
         pragma Import (Ada, F16, "ada__directories__finalize_spec");
      begin
         F16;
      end;
      E242 := E242 - 1;
      declare
         procedure F17;
         pragma Import (Ada, F17, "system__regexp__finalize_spec");
      begin
         F17;
      end;
      E188 := E188 - 1;
      declare
         procedure F18;
         pragma Import (Ada, F18, "system__pool_global__finalize_spec");
      begin
         F18;
      end;
      E124 := E124 - 1;
      declare
         procedure F19;
         pragma Import (Ada, F19, "ada__text_io__finalize_spec");
      begin
         F19;
      end;
      E235 := E235 - 1;
      declare
         procedure F20;
         pragma Import (Ada, F20, "ada__strings__unbounded__finalize_spec");
      begin
         F20;
      end;
      E261 := E261 - 1;
      declare
         procedure F21;
         pragma Import (Ada, F21, "system__storage_pools__subpools__finalize_spec");
      begin
         F21;
      end;
      E184 := E184 - 1;
      declare
         procedure F22;
         pragma Import (Ada, F22, "system__finalization_masters__finalize_spec");
      begin
         F22;
      end;
      declare
         procedure F23;
         pragma Import (Ada, F23, "system__file_io__finalize_body");
      begin
         E134 := E134 - 1;
         F23;
      end;
      declare
         procedure Reraise_Library_Exception_If_Any;
            pragma Import (Ada, Reraise_Library_Exception_If_Any, "__gnat_reraise_library_exception_if_any");
      begin
         Reraise_Library_Exception_If_Any;
      end;
   end finalize_library;

   procedure adafinal is
      procedure s_stalib_adafinal;
      pragma Import (Ada, s_stalib_adafinal, "system__standard_library__adafinal");

      procedure Runtime_Finalize;
      pragma Import (C, Runtime_Finalize, "__gnat_runtime_finalize");

   begin
      if not Is_Elaborated then
         return;
      end if;
      Is_Elaborated := False;
      Runtime_Finalize;
      s_stalib_adafinal;
   end adafinal;

   type No_Param_Proc is access procedure;
   pragma Favor_Top_Level (No_Param_Proc);

   procedure adainit is
      Main_Priority : Integer;
      pragma Import (C, Main_Priority, "__gl_main_priority");
      Time_Slice_Value : Integer;
      pragma Import (C, Time_Slice_Value, "__gl_time_slice_val");
      WC_Encoding : Character;
      pragma Import (C, WC_Encoding, "__gl_wc_encoding");
      Locking_Policy : Character;
      pragma Import (C, Locking_Policy, "__gl_locking_policy");
      Queuing_Policy : Character;
      pragma Import (C, Queuing_Policy, "__gl_queuing_policy");
      Task_Dispatching_Policy : Character;
      pragma Import (C, Task_Dispatching_Policy, "__gl_task_dispatching_policy");
      Priority_Specific_Dispatching : System.Address;
      pragma Import (C, Priority_Specific_Dispatching, "__gl_priority_specific_dispatching");
      Num_Specific_Dispatching : Integer;
      pragma Import (C, Num_Specific_Dispatching, "__gl_num_specific_dispatching");
      Main_CPU : Integer;
      pragma Import (C, Main_CPU, "__gl_main_cpu");
      Interrupt_States : System.Address;
      pragma Import (C, Interrupt_States, "__gl_interrupt_states");
      Num_Interrupt_States : Integer;
      pragma Import (C, Num_Interrupt_States, "__gl_num_interrupt_states");
      Unreserve_All_Interrupts : Integer;
      pragma Import (C, Unreserve_All_Interrupts, "__gl_unreserve_all_interrupts");
      Detect_Blocking : Integer;
      pragma Import (C, Detect_Blocking, "__gl_detect_blocking");
      Default_Stack_Size : Integer;
      pragma Import (C, Default_Stack_Size, "__gl_default_stack_size");
      Default_Secondary_Stack_Size : System.Parameters.Size_Type;
      pragma Import (C, Default_Secondary_Stack_Size, "__gnat_default_ss_size");
      Bind_Env_Addr : System.Address;
      pragma Import (C, Bind_Env_Addr, "__gl_bind_env_addr");

      procedure Runtime_Initialize (Install_Handler : Integer);
      pragma Import (C, Runtime_Initialize, "__gnat_runtime_initialize");

      Finalize_Library_Objects : No_Param_Proc;
      pragma Import (C, Finalize_Library_Objects, "__gnat_finalize_library_objects");
      Binder_Sec_Stacks_Count : Natural;
      pragma Import (Ada, Binder_Sec_Stacks_Count, "__gnat_binder_ss_count");
      Default_Sized_SS_Pool : System.Address;
      pragma Import (Ada, Default_Sized_SS_Pool, "__gnat_default_ss_pool");

   begin
      if Is_Elaborated then
         return;
      end if;
      Is_Elaborated := True;
      Main_Priority := -1;
      Time_Slice_Value := -1;
      WC_Encoding := 'b';
      Locking_Policy := ' ';
      Queuing_Policy := ' ';
      Task_Dispatching_Policy := ' ';
      Priority_Specific_Dispatching :=
        Local_Priority_Specific_Dispatching'Address;
      Num_Specific_Dispatching := 0;
      Main_CPU := -1;
      Interrupt_States := Local_Interrupt_States'Address;
      Num_Interrupt_States := 0;
      Unreserve_All_Interrupts := 0;
      Detect_Blocking := 0;
      Default_Stack_Size := -1;

      ada_main'Elab_Body;
      Default_Secondary_Stack_Size := System.Parameters.Runtime_Default_Sec_Stack_Size;
      Binder_Sec_Stacks_Count := 1;
      Default_Sized_SS_Pool := Sec_Default_Sized_Stacks'Address;

      Runtime_Initialize (1);

      Finalize_Library_Objects := finalize_library'access;

      Ada.Exceptions'Elab_Spec;
      System.Soft_Links'Elab_Spec;
      System.Exception_Table'Elab_Body;
      E024 := E024 + 1;
      Ada.Containers'Elab_Spec;
      E040 := E040 + 1;
      Ada.Io_Exceptions'Elab_Spec;
      E068 := E068 + 1;
      Ada.Numerics'Elab_Spec;
      E031 := E031 + 1;
      Ada.Strings'Elab_Spec;
      E055 := E055 + 1;
      Ada.Strings.Maps'Elab_Spec;
      E057 := E057 + 1;
      Ada.Strings.Maps.Constants'Elab_Spec;
      E060 := E060 + 1;
      Interfaces.C'Elab_Spec;
      E045 := E045 + 1;
      System.Exceptions'Elab_Spec;
      E025 := E025 + 1;
      System.Object_Reader'Elab_Spec;
      E084 := E084 + 1;
      System.Dwarf_Lines'Elab_Spec;
      E050 := E050 + 1;
      System.Os_Lib'Elab_Body;
      E073 := E073 + 1;
      System.Soft_Links.Initialize'Elab_Body;
      E017 := E017 + 1;
      E015 := E015 + 1;
      System.Traceback.Symbolic'Elab_Body;
      E039 := E039 + 1;
      E011 := E011 + 1;
      Ada.Assertions'Elab_Spec;
      E254 := E254 + 1;
      Ada.Strings.Utf_Encoding'Elab_Spec;
      E110 := E110 + 1;
      Ada.Tags'Elab_Spec;
      Ada.Tags'Elab_Body;
      E118 := E118 + 1;
      Ada.Strings.Text_Buffers'Elab_Spec;
      E108 := E108 + 1;
      Gnat'Elab_Spec;
      E191 := E191 + 1;
      Ada.Streams'Elab_Spec;
      E126 := E126 + 1;
      System.File_Control_Block'Elab_Spec;
      E138 := E138 + 1;
      System.Finalization_Root'Elab_Spec;
      E137 := E137 + 1;
      Ada.Finalization'Elab_Spec;
      E135 := E135 + 1;
      System.File_Io'Elab_Body;
      E134 := E134 + 1;
      System.Storage_Pools'Elab_Spec;
      E186 := E186 + 1;
      System.Finalization_Masters'Elab_Spec;
      System.Finalization_Masters'Elab_Body;
      E184 := E184 + 1;
      System.Storage_Pools.Subpools'Elab_Spec;
      E261 := E261 + 1;
      Ada.Strings.Unbounded'Elab_Spec;
      E235 := E235 + 1;
      Ada.Calendar'Elab_Spec;
      Ada.Calendar'Elab_Body;
      E159 := E159 + 1;
      Ada.Text_Io'Elab_Spec;
      Ada.Text_Io'Elab_Body;
      E124 := E124 + 1;
      System.Pool_Global'Elab_Spec;
      E188 := E188 + 1;
      System.Regexp'Elab_Spec;
      E242 := E242 + 1;
      Ada.Directories'Elab_Spec;
      Ada.Directories'Elab_Body;
      E225 := E225 + 1;
      E142 := E142 + 1;
      E140 := E140 + 1;
      E149 := E149 + 1;
      E146 := E146 + 1;
      Aunit.Tests'Elab_Spec;
      E182 := E182 + 1;
      Aunit.Time_Measure'Elab_Spec;
      E153 := E153 + 1;
      Aunit.Test_Results'Elab_Spec;
      E151 := E151 + 1;
      Aunit.Assertions'Elab_Spec;
      Aunit.Assertions'Elab_Body;
      E144 := E144 + 1;
      Aunit.Test_Filters'Elab_Spec;
      Aunit.Simple_Test_Cases'Elab_Spec;
      E199 := E199 + 1;
      E197 := E197 + 1;
      Aunit.Reporter'Elab_Spec;
      E194 := E194 + 1;
      Aunit.Reporter.Text'Elab_Spec;
      E211 := E211 + 1;
      Aunit.Test_Cases'Elab_Spec;
      E221 := E221 + 1;
      Aunit.Test_Suites'Elab_Spec;
      E219 := E219 + 1;
      E217 := E217 + 1;
      E250 := E250 + 1;
      E246 := E246 + 1;
      E248 := E248 + 1;
      Fixture_Reader'Elab_Spec;
      E244 := E244 + 1;
      Fixture_Replay'Elab_Spec;
      E267 := E267 + 1;
      Part2_Tests'Elab_Spec;
      Part2_Tests'Elab_Body;
      E223 := E223 + 1;
      E281 := E281 + 1;
      Part3_Tests'Elab_Spec;
      Part3_Tests'Elab_Body;
      E279 := E279 + 1;
      E285 := E285 + 1;
      Part4_Tests'Elab_Spec;
      Part4_Tests'Elab_Body;
      E283 := E283 + 1;
      E289 := E289 + 1;
      E291 := E291 + 1;
      Part5_Tests'Elab_Spec;
      Part5_Tests'Elab_Body;
      E287 := E287 + 1;
   end adainit;

   procedure Ada_Main_Program;
   pragma Import (Ada, Ada_Main_Program, "_ada_test_runner");

   function main
     (argc : Integer;
      argv : System.Address;
      envp : System.Address)
      return Integer
   is
      procedure Initialize (Addr : System.Address);
      pragma Import (C, Initialize, "__gnat_initialize");

      procedure Finalize;
      pragma Import (C, Finalize, "__gnat_finalize");
      SEH : aliased array (1 .. 2) of Integer;

      Ensure_Reference : aliased System.Address := Ada_Main_Program_Name'Address;
      pragma Volatile (Ensure_Reference);

   begin
      if gnat_argc = 0 then
         gnat_argc := argc;
         gnat_argv := argv;
      end if;
      gnat_envp := envp;

      Initialize (SEH'Address);
      adainit;
      Ada_Main_Program;
      adafinal;
      Finalize;
      return (gnat_exit_status);
   end;

--  BEGIN Object file/option list
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130498-42d0332582424a3c99204d22f6b60932/demand-fab7a3f321df480687c2b2817f93a9cd-20261215-032752/work/ada/tests/obj/tests/fixture_reader.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130498-42d0332582424a3c99204d22f6b60932/demand-fab7a3f321df480687c2b2817f93a9cd-20261215-032752/work/ada/tests/obj/tests/fixture_replay.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130498-42d0332582424a3c99204d22f6b60932/demand-fab7a3f321df480687c2b2817f93a9cd-20261215-032752/work/ada/tests/obj/tests/part2_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130498-42d0332582424a3c99204d22f6b60932/demand-fab7a3f321df480687c2b2817f93a9cd-20261215-032752/work/ada/tests/obj/tests/part3_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130498-42d0332582424a3c99204d22f6b60932/demand-fab7a3f321df480687c2b2817f93a9cd-20261215-032752/work/ada/tests/obj/tests/part4_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130498-42d0332582424a3c99204d22f6b60932/demand-fab7a3f321df480687c2b2817f93a9cd-20261215-032752/work/ada/tests/obj/tests/part5_tests.o
   --   /home/kevin/.cache/skybuild-keeper-runs/run-130498-42d0332582424a3c99204d22f6b60932/demand-fab7a3f321df480687c2b2817f93a9cd-20261215-032752/work/ada/tests/obj/tests/test_runner.o
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-130498-42d0332582424a3c99204d22f6b60932/demand-fab7a3f321df480687c2b2817f93a9cd-20261215-032752/work/ada/tests/obj/tests/
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-130498-42d0332582424a3c99204d22f6b60932/demand-fab7a3f321df480687c2b2817f93a9cd-20261215-032752/work/ada/tests/obj/tests/
   --   -L/usr/lib/x86_64-linux-gnu/ada/adalib/aunit/
   --   -L/home/kevin/.cache/skybuild-keeper-runs/run-130498-42d0332582424a3c99204d22f6b60932/demand-fab7a3f321df480687c2b2817f93a9cd-20261215-032752/work/ada/obj/libdir/
   --   -L/usr/lib/gcc/x86_64-linux-gnu/14/adalib/
   --   -shared
   --   -lgnat-14
   --   -lm
   --   -ldl
--  END Object file/option list   

end ada_main;
