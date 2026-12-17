       IDENTIFICATION DIVISION.
       PROGRAM-ID. EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMTWOPH.
       COPY RMFLOAT.
       01 QUALITY       COMP-2 VALUE 0.25.
       01 VOID-FRACTION COMP-2 VALUE 0.
       01 VOID-F32      COMP-1 VALUE 0.
       01 RESULT-TEXT   PIC -9.9(9).
       PROCEDURE DIVISION.
           MOVE 1000.0 TO RM-RHO-LIQUID
           MOVE 1.5 TO RM-RHO-GAS
           MOVE 0.001 TO RM-MU-LIQUID
           MOVE 0.00002 TO RM-MU-GAS
           MOVE 0.25 TO RM-F32-ARG (1)
           MOVE 1000.0 TO RM-F32-RHO-LIQUID
           MOVE 1.5 TO RM-F32-RHO-GAS
           MOVE 0.001 TO RM-F32-MU-LIQUID
           MOVE 0.00002 TO RM-F32-MU-GAS
           CALL STATIC "rm_fluidtwophase_homogeneous_void_fraction"
               USING BY VALUE QUALITY
                     BY REFERENCE RM-PHASES
                     BY REFERENCE VOID-FRACTION
                     BY VALUE 0
               RETURNING RM-STATUS
           END-CALL
           DISPLAY "status " RM-STATUS
           MOVE VOID-FRACTION TO RESULT-TEXT
           DISPLAY "void fraction " RESULT-TEXT
           CALL STATIC "rm_fluidtwophase_homogeneous_void_fraction_f32"
               USING BY VALUE RM-F32-VALUE (1)
                     BY REFERENCE RM-PHASES-F32
                     BY REFERENCE VOID-F32
                     BY VALUE 0
               RETURNING RM-STATUS
           END-CALL
           DISPLAY "status " RM-STATUS
           MOVE VOID-F32 TO RESULT-TEXT
           DISPLAY "void fraction f32 " RESULT-TEXT
           MOVE 1.5 TO QUALITY
           CALL STATIC "rm_fluidtwophase_homogeneous_void_fraction"
               USING BY VALUE QUALITY
                     BY REFERENCE RM-PHASES
                     BY REFERENCE VOID-FRACTION
                     BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
           END-CALL
           DISPLAY "status " RM-STATUS
           DISPLAY "field " FUNCTION TRIM(RM-DETAIL-FIELD)
           STOP RUN.
