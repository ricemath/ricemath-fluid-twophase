      *> Slots for float arguments passed BY VALUE (f32 calls).
      *> cobc calls a C function without a prototype, so a COMP-1
      *> argument BY VALUE would reach the function as a double.
      *> Move the float to RM-F32-ARG (k), then pass RM-F32-VALUE (k)
      *> BY VALUE. The float sits in the low half of the 8 bytes, where
      *> the C function reads it (x86-64 and AArch64).
       01 RM-F32-ARGS.
          05 RM-F32-SLOT OCCURS 16 TIMES.
             10 RM-F32-ARG     COMP-1.
             10 FILLER         PIC X(4).
       01 RM-F32-VALUES REDEFINES RM-F32-ARGS.
          05 RM-F32-VALUE      COMP-2 OCCURS 16 TIMES.
