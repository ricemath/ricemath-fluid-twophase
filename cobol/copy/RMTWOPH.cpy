      *> Structs of ricemath_fluidtwophase.h as COBOL records.
      *> double is COMP-2, float is COMP-1, int32_t is BINARY-LONG,
      *> uint32_t is BINARY-LONG UNSIGNED, uint64_t is BINARY-DOUBLE
      *> UNSIGNED. The fields have no padding, as in the C layout.
      *> rm_fluidtwophase_phases
       01 RM-PHASES.
          05 RM-RHO-LIQUID     COMP-2.
          05 RM-RHO-GAS        COMP-2.
          05 RM-MU-LIQUID      COMP-2.
          05 RM-MU-GAS         COMP-2.
      *> rm_fluidtwophase_phases_f32
       01 RM-PHASES-F32.
          05 RM-F32-RHO-LIQUID COMP-1.
          05 RM-F32-RHO-GAS    COMP-1.
          05 RM-F32-MU-LIQUID  COMP-1.
          05 RM-F32-MU-GAS     COMP-1.
      *> rm_fluidtwophase_error_detail
       01 RM-ERROR-DETAIL.
          05 RM-DETAIL-CODE           BINARY-LONG.
          05 RM-DETAIL-SET            BINARY-LONG UNSIGNED.
          05 RM-DETAIL-EXPECTED       BINARY-DOUBLE UNSIGNED.
          05 RM-DETAIL-FOUND          BINARY-DOUBLE UNSIGNED.
          05 RM-DETAIL-INDEX          BINARY-DOUBLE UNSIGNED.
          05 RM-DETAIL-EXPECTED-VALUE COMP-2.
          05 RM-DETAIL-FOUND-VALUE    COMP-2.
          05 RM-DETAIL-FIELD          PIC X(32).
          05 RM-DETAIL-REASON         PIC X(128).
      *> Status of a call: 0, or kind + 256 * (k + 1).
       01 RM-STATUS                   BINARY-LONG.
      *> Constructor CALL form (PROCEDURE DIVISION):
      *> CALL STATIC "rm_fluidtwophase_phases_new"
      *>   USING BY VALUE RM-RHO-LIQUID RM-RHO-GAS
      *>     RM-MU-LIQUID RM-MU-GAS BY REFERENCE RM-PHASES
      *>     RM-ERROR-DETAIL RETURNING RM-STATUS END-CALL.
      *> Version CALL form, returning a USAGE POINTER:
      *> CALL STATIC "rm_fluidtwophase_version"
      *>   RETURNING VERSION-POINTER END-CALL.
