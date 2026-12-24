      *> Checks what the replay does not: phases_new, the optional detail,
      *> names, texts and constants. A wrong input must give a status and
      *> must not stop the program.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. API.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMTWOPH.
       COPY RMCONST.
       COPY RMFLOAT.
       01 FAILURES         BINARY-LONG VALUE 0.
       01 FAIL-TEXT        PIC Z(8)9.
       01 CK-OK            PIC X.
       01 CK-WHAT          PIC X(70).
       01 QUALITY          COMP-2.
       01 OUT-D            COMP-2.
       01 OUT-F32          COMP-1.
       01 DIFF             COMP-2.
       01 NOT-A-NUMBER-BITS BINARY-DOUBLE UNSIGNED VALUE 9221120237041090560.
       01 NOT-A-NUMBER REDEFINES NOT-A-NUMBER-BITS COMP-2.
       01 NOTHING-PHASES.
          05 NOTHING-FIELD COMP-2 OCCURS 4 TIMES VALUE 0.
       01 GOOD-PHASES.
          05 GOOD-FIELD    COMP-2 OCCURS 4 TIMES.
       01 TEXT-POINTER     USAGE POINTER.
       01 TEXT-VALUE       PIC X(64) BASED.
       01 TEXT-COPY        PIC X(64).
       01 KIND             BINARY-LONG.
       01 CODE-ARG         BINARY-LONG.
       PROCEDURE DIVISION.
       MAIN-PARA.
           PERFORM TEST-PHASES
           PERFORM TEST-ERRORS
           PERFORM TEST-NAMES
           IF FAILURES > 0
               MOVE FAILURES TO FAIL-TEXT
               DISPLAY "api: " FUNCTION TRIM (FAIL-TEXT)
                   " checks failed"
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "api: all checks passed"
           END-IF
           STOP RUN.

       CHECK.
           IF CK-OK NOT = "Y"
               ADD 1 TO FAILURES
               DISPLAY "FAIL: " FUNCTION TRIM (CK-WHAT)
           END-IF.

       TEST-PHASES.
           MOVE 998.2 TO RM-RHO-LIQUID
           MOVE 1.204 TO RM-RHO-GAS
           MOVE 1.002E-3 TO RM-MU-LIQUID
           MOVE 1.81E-5 TO RM-MU-GAS
           MOVE 0 TO RM-RHO-LIQUID
           MOVE 0 TO RM-RHO-GAS
           CALL STATIC "rm_fluidtwophase_phases_new"
               USING BY VALUE GOOD-FIELD (1)
                     BY VALUE GOOD-FIELD (1)
                     BY VALUE GOOD-FIELD (1)
                     BY VALUE GOOD-FIELD (1)
                     BY REFERENCE RM-PHASES
                     BY VALUE 0
               RETURNING RM-STATUS
           END-CALL
           MOVE "a call with zero densities is rejected" TO CK-WHAT
           MOVE "N" TO CK-OK
           IF RM-STATUS = RM-INVALID-INPUT + 256 * 1
               MOVE "Y" TO CK-OK
           END-IF
           PERFORM CHECK
           MOVE 998.2 TO GOOD-FIELD (1)
           MOVE 1.204 TO GOOD-FIELD (2)
           MOVE 1.002E-3 TO GOOD-FIELD (3)
           MOVE 1.81E-5 TO GOOD-FIELD (4)
           CALL STATIC "rm_fluidtwophase_phases_new"
               USING BY VALUE GOOD-FIELD (1)
                     BY VALUE GOOD-FIELD (2)
                     BY VALUE GOOD-FIELD (3)
                     BY VALUE GOOD-FIELD (4)
                     BY REFERENCE RM-PHASES
                     BY VALUE 0
               RETURNING RM-STATUS
           END-CALL
           MOVE "phases are accepted" TO CK-WHAT
           MOVE "N" TO CK-OK
           IF RM-STATUS = RM-OK
               MOVE "Y" TO CK-OK
           END-IF
           PERFORM CHECK
           COMPUTE DIFF = RM-RHO-LIQUID - 998.2
           MOVE "rho_liquid is stored" TO CK-WHAT
           MOVE "N" TO CK-OK
           IF DIFF < 1.0E-9 AND DIFF > -1.0E-9
               MOVE "Y" TO CK-OK
           END-IF
           PERFORM CHECK
           COMPUTE DIFF = RM-MU-GAS - 1.81E-5
           MOVE "mu_gas is stored" TO CK-WHAT
           MOVE "N" TO CK-OK
           IF DIFF < 1.0E-17 AND DIFF > -1.0E-17
               MOVE "Y" TO CK-OK
           END-IF
           PERFORM CHECK
      *> The gas may not be denser than the liquid: input 2 is wrong,
      *> and the old value stays.
           MOVE 1.0 TO GOOD-FIELD (1)
           MOVE 2.0 TO GOOD-FIELD (2)
           MOVE 1.0E-3 TO GOOD-FIELD (3)
           MOVE 1.0E-5 TO GOOD-FIELD (4)
           MOVE LOW-VALUES TO RM-ERROR-DETAIL
           CALL STATIC "rm_fluidtwophase_phases_new"
               USING BY VALUE GOOD-FIELD (1)
                     BY VALUE GOOD-FIELD (2)
                     BY VALUE GOOD-FIELD (3)
                     BY VALUE GOOD-FIELD (4)
                     BY REFERENCE RM-PHASES
                     BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
           END-CALL
           MOVE "a dense gas is rejected at position 2" TO CK-WHAT
           MOVE "N" TO CK-OK
           IF RM-STATUS = RM-INVALID-INPUT + 256 * 2
               MOVE "Y" TO CK-OK
           END-IF
           PERFORM CHECK
           MOVE "the detail names rho_gas" TO CK-WHAT
           MOVE "N" TO CK-OK
           IF RM-DETAIL-FIELD (1:7) = "rho_gas"
               AND RM-DETAIL-FIELD (8:1) = LOW-VALUE
               MOVE "Y" TO CK-OK
           END-IF
           PERFORM CHECK
           MOVE "the detail gives a reason" TO CK-WHAT
           MOVE "N" TO CK-OK
           IF RM-DETAIL-REASON (1:1) NOT = LOW-VALUE
               MOVE "Y" TO CK-OK
           END-IF
           PERFORM CHECK
           MOVE "a failed call leaves the phases unchanged" TO CK-WHAT
           MOVE "N" TO CK-OK
           IF RM-RHO-LIQUID > 998.0
               MOVE "Y" TO CK-OK
           END-IF
           PERFORM CHECK
      *> 32-bit phases: the four floats are passed in four slots.
           MOVE 998.2 TO RM-F32-ARG (1)
           MOVE 1.204 TO RM-F32-ARG (2)
           MOVE 1.002E-3 TO RM-F32-ARG (3)
           MOVE 1.81E-5 TO RM-F32-ARG (4)
           CALL STATIC "rm_fluidtwophase_phases_new_f32"
               USING BY VALUE RM-F32-VALUE (1)
                     BY VALUE RM-F32-VALUE (2)
                     BY VALUE RM-F32-VALUE (3)
                     BY VALUE RM-F32-VALUE (4)
                     BY REFERENCE RM-PHASES-F32
                     BY VALUE 0
               RETURNING RM-STATUS
           END-CALL
           MOVE "32-bit phases are accepted" TO CK-WHAT
           MOVE "N" TO CK-OK
           IF RM-STATUS = RM-OK
               MOVE "Y" TO CK-OK
           END-IF
           PERFORM CHECK
           COMPUTE DIFF = RM-F32-MU-GAS - 1.81E-5
           MOVE "32-bit mu_gas is stored" TO CK-WHAT
           MOVE "N" TO CK-OK
           IF DIFF < 1.0E-10 AND DIFF > -1.0E-10
               MOVE "Y" TO CK-OK
           END-IF
           PERFORM CHECK.

       TEST-ERRORS.
           MOVE 998.2 TO RM-RHO-LIQUID
           MOVE 1.204 TO RM-RHO-GAS
           MOVE 1.002E-3 TO RM-MU-LIQUID
           MOVE 1.81E-5 TO RM-MU-GAS
           MOVE -7 TO OUT-D
           MOVE 2.0 TO QUALITY
           CALL STATIC "rm_fluidtwophase_homogeneous_void_fraction"
               USING BY VALUE QUALITY
                     BY REFERENCE RM-PHASES
                     BY REFERENCE OUT-D
                     BY VALUE 0
               RETURNING RM-STATUS
           END-CALL
           PERFORM STATUS-KIND
           MOVE "a quality of 2 is rejected without a detail" TO CK-WHAT
           MOVE "N" TO CK-OK
           IF KIND = RM-INVALID-INPUT
               MOVE "Y" TO CK-OK
           END-IF
           PERFORM CHECK
           MOVE "a failed call leaves the result unchanged" TO CK-WHAT
           MOVE "N" TO CK-OK
           IF OUT-D < -6
               MOVE "Y" TO CK-OK
           END-IF
           PERFORM CHECK
           MOVE LOW-VALUES TO RM-ERROR-DETAIL
           CALL STATIC "rm_fluidtwophase_zivi_void_fraction"
               USING BY VALUE NOT-A-NUMBER
                     BY REFERENCE RM-PHASES
                     BY REFERENCE OUT-D
                     BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
           END-CALL
           MOVE "a quality that is not a number is rejected" TO CK-WHAT
           MOVE "N" TO CK-OK
           IF RM-STATUS = RM-INVALID-INPUT + 256 * 1
               AND RM-DETAIL-FIELD (1:1) = "x"
               MOVE "Y" TO CK-OK
           END-IF
           PERFORM CHECK
           MOVE 0 TO QUALITY
           CALL STATIC "rm_fluidtwophase_lockhart_martinelli_xtt"
               USING BY VALUE QUALITY
                     BY REFERENCE RM-PHASES
                     BY REFERENCE OUT-D
                     BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
           END-CALL
           PERFORM STATUS-KIND
           MOVE "a quality of 0 has no Martinelli parameter" TO CK-WHAT
           MOVE "N" TO CK-OK
           IF KIND = RM-NO-VALUE
               MOVE "Y" TO CK-OK
           END-IF
           PERFORM CHECK
           MOVE 0.5 TO QUALITY
           CALL STATIC "rm_fluidtwophase_zivi_void_fraction"
               USING BY VALUE QUALITY
                     BY REFERENCE NOTHING-PHASES
                     BY REFERENCE OUT-D
                     BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
           END-CALL
           PERFORM STATUS-KIND
           MOVE "phases that were never set are rejected" TO CK-WHAT
           MOVE "N" TO CK-OK
           IF KIND = RM-INVALID-INPUT
               MOVE "Y" TO CK-OK
           END-IF
           PERFORM CHECK
           CALL STATIC "rm_fluidtwophase_zivi_void_fraction"
               USING BY VALUE QUALITY
                     BY REFERENCE RM-PHASES
                     BY REFERENCE OUT-D
                     BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
           END-CALL
           MOVE "a good call after an error clears the detail"
               TO CK-WHAT
           MOVE "N" TO CK-OK
           IF RM-STATUS = RM-OK AND RM-DETAIL-CODE = 0
               MOVE "Y" TO CK-OK
           END-IF
           PERFORM CHECK
      *> A null pointer for the result gives kind 3, not a stop.
           CALL STATIC "rm_fluidtwophase_zivi_void_fraction"
               USING BY VALUE QUALITY
                     BY REFERENCE RM-PHASES
                     BY VALUE 0
                     BY VALUE 0
               RETURNING RM-STATUS
           END-CALL
           PERFORM STATUS-KIND
           MOVE "a null result pointer gives kind 3" TO CK-WHAT
           MOVE "N" TO CK-OK
           IF KIND = RM-NULL-POINTER
               MOVE "Y" TO CK-OK
           END-IF
           PERFORM CHECK.

       STATUS-KIND.
           MOVE RM-STATUS TO CODE-ARG
           CALL STATIC "rm_fluidtwophase_error_kind"
               USING BY VALUE CODE-ARG
               RETURNING KIND
           END-CALL.

       TEST-NAMES.
           COMPUTE CODE-ARG = RM-INVALID-INPUT + 256
           PERFORM KIND-NAME
           MOVE "name of kind 1" TO CK-WHAT
           MOVE "N" TO CK-OK
           IF TEXT-COPY = "invalid_input"
               MOVE "Y" TO CK-OK
           END-IF
           PERFORM CHECK
           MOVE RM-NO-VALUE TO CODE-ARG
           PERFORM KIND-NAME
           MOVE "name of kind 2" TO CK-WHAT
           MOVE "N" TO CK-OK
           IF TEXT-COPY = "no_value"
               MOVE "Y" TO CK-OK
           END-IF
           PERFORM CHECK
           CALL STATIC "rm_fluidtwophase_version"
               RETURNING TEXT-POINTER
           END-CALL
           PERFORM COPY-TEXT
           MOVE "the version is not empty" TO CK-WHAT
           MOVE "N" TO CK-OK
           IF TEXT-COPY NOT = SPACES
               MOVE "Y" TO CK-OK
           END-IF
           PERFORM CHECK
      *> With a Martinelli parameter of 1 the multiplier is 1 + C + 1.
           MOVE 1.0 TO QUALITY
           MOVE RM-CHISHOLM-C-TT TO DIFF
           CALL STATIC "rm_fluidtwophase_chisholm_liquid_multiplier"
               USING BY VALUE QUALITY
                     BY VALUE DIFF
                     BY REFERENCE OUT-D
                     BY VALUE 0
               RETURNING RM-STATUS
           END-CALL
           COMPUTE DIFF = OUT-D - 22
           MOVE "the constant C is 20" TO CK-WHAT
           MOVE "N" TO CK-OK
           IF RM-STATUS = RM-OK AND DIFF < 1.0E-12 AND DIFF > -1.0E-12
               MOVE "Y" TO CK-OK
           END-IF
           PERFORM CHECK.

       KIND-NAME.
           CALL STATIC "rm_fluidtwophase_error_kind_name"
               USING BY VALUE CODE-ARG
               RETURNING TEXT-POINTER
           END-CALL
           PERFORM COPY-TEXT.

      *> Copy the C string at TEXT-POINTER up to its end (it is static).
       COPY-TEXT.
           MOVE SPACES TO TEXT-COPY
           SET ADDRESS OF TEXT-VALUE TO TEXT-POINTER
           UNSTRING TEXT-VALUE DELIMITED BY LOW-VALUE INTO TEXT-COPY
           END-UNSTRING.
