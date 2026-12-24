      *> Replays every row of the results file (environment variable
      *> RICEMATH_FLUID_TWOPHASE_RESULTS, made from the test data of
      *> the repository) and compares status, result bits and the name
      *> of the wrong input. Columns: R, precision, function number,
      *> label, input bits, result bits, status, field.
      *> The bits are read on a little-endian machine.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. REPLAY.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT RESULTS ASSIGN TO DYNAMIC RESULTS-PATH
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD RESULTS.
       01 RESULTS-LINE        PIC X(1024).
       WORKING-STORAGE SECTION.
       COPY RMTWOPH.
       COPY RMFLOAT.
       01 PHASES-RAW          PIC X(32).
       01 PHASES-OUT.
          05 RM-OUT-RHO-LIQUID COMP-2.
          05 RM-OUT-RHO-GAS    COMP-2.
          05 RM-OUT-MU-LIQUID  COMP-2.
          05 RM-OUT-MU-GAS     COMP-2.
       01 PHASES-OUT-RAW REDEFINES PHASES-OUT PIC X(32).
       01 PHASES-OUT-F32.
          05 RM-OUT-F32-RHO-LIQUID COMP-1.
          05 RM-OUT-F32-RHO-GAS    COMP-1.
          05 RM-OUT-F32-MU-LIQUID  COMP-1.
          05 RM-OUT-F32-MU-GAS     COMP-1.
       01 RESULTS-PATH        PIC X(1024).
       01 TAB                 PIC X VALUE X"09".
       01 NUL                 PIC X VALUE X"00".
       01 EOF-FLAG            PIC X VALUE "N".
       01 ROWS                BINARY-LONG VALUE 0.
       01 FAILURES            BINARY-LONG VALUE 0.
       01 ROW-OK              PIC X VALUE "Y".
       01 END-WANT            PIC X(20).
       01 END-LINE            PIC X(20) VALUE SPACES.
       01 ROWS-TEXT           PIC Z(8)9.
       01 FAIL-TEXT           PIC Z(8)9.
       01 SEEN-TABLE.
          05 SEEN-FUNCTION OCCURS 60 TIMES.
             10 SEEN         BINARY-LONG OCCURS 2 TIMES VALUE 0.
      *> Count of input numbers of each function; phases are four.
       01 INPUT-COUNTS.
          05 FILLER PIC X(46) VALUE
           "0505050506050505050502020203030404040306060606".
          05 FILLER PIC X(48) VALUE
           "110506070707080802040408060505050809050808091311".
          05 FILLER PIC X(26) VALUE
           "02020401010803010302020304".
       01 INPUT-COUNTS-TABLE REDEFINES INPUT-COUNTS.
          05 INPUT-COUNT      PIC 99 OCCURS 60 TIMES.
       01 COL-ROW             PIC X(8).
       01 COL-PRECISION       PIC X(8).
       01 COL-ID              PIC X(8).
       01 COL-LABEL           PIC X(80).
       01 COL-BITS            PIC X(400).
       01 COL-RESULT          PIC X(40).
       01 COL-STATUS          PIC X(12).
       01 COL-FIELD           PIC X(64).
       01 FUNC-NO         BINARY-LONG.
       01 N                   BINARY-LONG.
       01 I                   BINARY-LONG.
       01 PK                  BINARY-LONG.
       01 PRECISION-K         BINARY-LONG.
       01 WANT-STATUS         BINARY-LONG.
       01 BITS-LENGTH         BINARY-LONG.
       01 HEX-FROM            BINARY-LONG.
       01 HEX-K               BINARY-LONG.
       01 HEX-CODE            BINARY-LONG.
       01 HEX-HIGH            BINARY-LONG.
       01 HEX-VALUE           BINARY-LONG.
       01 HEX-SOURCE          PIC X(400).
       01 HEX-BYTES           PIC X(8).
       01 BYTE-TABLE-TEXT     PIC X(256).
       01 XBUF.
          05 XB               PIC X(8) OCCURS 16 TIMES.
       01 XVALUES REDEFINES XBUF.
          05 XV               COMP-2 OCCURS 16 TIMES.
       01 UNTOUCHED           COMP-2 VALUE -12345.0.
       01 UNTOUCHED-BYTES REDEFINES UNTOUCHED PIC X(8).
       01 OUT-D               COMP-2.
       01 OUT-D-BYTES REDEFINES OUT-D PIC X(8).
       01 OUT-F32             COMP-1.
       01 WANT-BYTES          PIC X(8).
       01 GOT-FIELD           PIC X(64).
       01 WANT-FIELD          PIC X(64).
       PROCEDURE DIVISION.
       MAIN-PARA.
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 256
               MOVE FUNCTION CHAR (I) TO BYTE-TABLE-TEXT (I:1)
           END-PERFORM
           ACCEPT RESULTS-PATH FROM ENVIRONMENT
               "RICEMATH_FLUID_TWOPHASE_RESULTS"
           IF RESULTS-PATH = SPACES
               DISPLAY "RICEMATH_FLUID_TWOPHASE_RESULTS is not set"
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           OPEN INPUT RESULTS
           PERFORM UNTIL EOF-FLAG = "Y"
               READ RESULTS
                   AT END MOVE "Y" TO EOF-FLAG
                   NOT AT END PERFORM ONE-LINE
               END-READ
           END-PERFORM
           CLOSE RESULTS
           MOVE ROWS TO ROWS-TEXT
           MOVE SPACES TO END-WANT
           STRING "END " FUNCTION TRIM (ROWS-TEXT)
               DELIMITED BY SIZE INTO END-WANT
           IF END-LINE NOT = END-WANT
               DISPLAY "FAIL: the results file is not complete"
               ADD 1 TO FAILURES
           END-IF
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > 60
               IF SEEN (I, 1) = 0 OR SEEN (I, 2) = 0
                   DISPLAY "FAIL: a function has no row"
                   ADD 1 TO FAILURES
               END-IF
           END-PERFORM
           MOVE FAILURES TO FAIL-TEXT
           DISPLAY "replay: " FUNCTION TRIM (ROWS-TEXT) " rows, "
               FUNCTION TRIM (FAIL-TEXT) " failures"
           IF FAILURES NOT = 0
               MOVE 1 TO RETURN-CODE
           END-IF
           STOP RUN.

       ONE-LINE.
           IF RESULTS-LINE (1:1) = "R" AND RESULTS-LINE (2:1) = TAB
               ADD 1 TO ROWS
               PERFORM CHECK-ROW
           ELSE
               MOVE RESULTS-LINE (1:20) TO END-LINE
           END-IF.

       FAIL-ROW.
           ADD 1 TO FAILURES
           MOVE "N" TO ROW-OK.

       CHECK-ROW.
           MOVE "Y" TO ROW-OK
           MOVE SPACES TO COL-BITS COL-RESULT COL-FIELD COL-LABEL
           UNSTRING RESULTS-LINE DELIMITED BY TAB
               INTO COL-ROW COL-PRECISION COL-ID COL-LABEL COL-BITS
                    COL-RESULT COL-STATUS COL-FIELD
           END-UNSTRING
           MOVE FUNCTION NUMVAL (COL-ID) TO FUNC-NO
           MOVE FUNCTION NUMVAL (COL-STATUS) TO WANT-STATUS
           IF FUNC-NO < 0 OR FUNC-NO > 59
               DISPLAY "FAIL: " FUNCTION TRIM (COL-LABEL)
                   ": unknown function"
               PERFORM FAIL-ROW
               EXIT PARAGRAPH
           END-IF
           MOVE INPUT-COUNT (FUNC-NO + 1) TO N
           COMPUTE BITS-LENGTH =
               FUNCTION LENGTH (FUNCTION TRIM (COL-BITS))
           IF BITS-LENGTH NOT = 17 * N - 1
               DISPLAY "FAIL: " FUNCTION TRIM (COL-LABEL)
                   ": wrong count of inputs"
               PERFORM FAIL-ROW
               EXIT PARAGRAPH
           END-IF
           MOVE COL-BITS TO HEX-SOURCE
           PERFORM VARYING I FROM 1 BY 1 UNTIL I > N
               COMPUTE HEX-FROM = (I - 1) * 17 + 1
               PERFORM HEX-TO-BYTES
               MOVE HEX-BYTES TO XB (I)
           END-PERFORM
           MOVE UNTOUCHED TO OUT-D
           MOVE UNTOUCHED TO OUT-F32
           MOVE LOW-VALUES TO RM-ERROR-DETAIL
           IF COL-PRECISION = "f32"
               MOVE 2 TO PRECISION-K
               PERFORM VARYING I FROM 1 BY 1 UNTIL I > N
                   MOVE XV (I) TO RM-F32-ARG (I)
               END-PERFORM
               PERFORM CALL-F32
               MOVE OUT-F32 TO OUT-D
           ELSE
               MOVE 1 TO PRECISION-K
               PERFORM CALL-F64
           END-IF
           ADD 1 TO SEEN (FUNC-NO + 1, PRECISION-K)
           IF RM-STATUS NOT = WANT-STATUS
               DISPLAY "FAIL: " FUNCTION TRIM (COL-LABEL)
                   ": status differs"
               PERFORM FAIL-ROW
           END-IF
           MOVE SPACES TO GOT-FIELD
           UNSTRING RM-DETAIL-FIELD DELIMITED BY NUL INTO GOT-FIELD
           END-UNSTRING
           IF COL-FIELD = "-"
               MOVE SPACES TO WANT-FIELD
           ELSE
               MOVE COL-FIELD TO WANT-FIELD
           END-IF
           IF GOT-FIELD NOT = WANT-FIELD
               DISPLAY "FAIL: " FUNCTION TRIM (COL-LABEL)
                   ": field differs"
               PERFORM FAIL-ROW
           END-IF
           IF WANT-STATUS = 0
               MOVE SPACES TO HEX-SOURCE
               MOVE COL-RESULT TO HEX-SOURCE
               MOVE 1 TO HEX-FROM
               PERFORM HEX-TO-BYTES
               MOVE HEX-BYTES TO WANT-BYTES
           ELSE
               MOVE UNTOUCHED-BYTES TO WANT-BYTES
           END-IF
           IF OUT-D-BYTES NOT = WANT-BYTES
               DISPLAY "FAIL: " FUNCTION TRIM (COL-LABEL)
                   ": result bits differ"
               PERFORM FAIL-ROW
           END-IF.

      *> Sixteen hex digits at HEX-FROM of HEX-SOURCE to HEX-BYTES,
      *> least significant byte first.
       HEX-TO-BYTES.
           PERFORM VARYING HEX-K FROM 0 BY 1 UNTIL HEX-K > 7
               MOVE 0 TO HEX-VALUE
               PERFORM 2 TIMES
                   COMPUTE HEX-CODE = FUNCTION ORD (
                       HEX-SOURCE (HEX-FROM:1)) - 1
                   IF HEX-CODE < 58
                       SUBTRACT 48 FROM HEX-CODE
                   ELSE
                       SUBTRACT 87 FROM HEX-CODE
                   END-IF
                   COMPUTE HEX-VALUE = HEX-VALUE * 16 + HEX-CODE
                   ADD 1 TO HEX-FROM
               END-PERFORM
               MOVE BYTE-TABLE-TEXT (HEX-VALUE + 1:1)
                   TO HEX-BYTES (8 - HEX-K:1)
           END-PERFORM
           SUBTRACT 16 FROM HEX-FROM.

       LOAD-PHASES.
           MOVE XBUF ((PK - 1) * 8 + 1:32) TO PHASES-RAW
           MOVE PHASES-RAW TO RM-PHASES.

       LOAD-PHASES-OUT.
           MOVE XBUF ((PK - 1) * 8 + 1:32) TO PHASES-OUT-RAW.

       LOAD-PHASES-F32.
           MOVE XV (PK) TO RM-F32-RHO-LIQUID
           MOVE XV (PK + 1) TO RM-F32-RHO-GAS
           MOVE XV (PK + 2) TO RM-F32-MU-LIQUID
           MOVE XV (PK + 3) TO RM-F32-MU-GAS.

       LOAD-PHASES-OUT-F32.
           MOVE XV (PK) TO RM-OUT-F32-RHO-LIQUID
           MOVE XV (PK + 1) TO RM-OUT-F32-RHO-GAS
           MOVE XV (PK + 2) TO RM-OUT-F32-MU-LIQUID
           MOVE XV (PK + 3) TO RM-OUT-F32-MU-GAS.

       CALL-F64.
           EVALUATE FUNC-NO
             WHEN 0
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_homogeneous_void_fraction"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 1
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_homogeneous_density"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 2
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_mcadams_viscosity"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 3
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_lockhart_martinelli_xtt"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 4
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_slip_void_fraction"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                         BY VALUE XV (6)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 5
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_zivi_void_fraction"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 6
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_chisholm_void_fraction"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 7
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_smith_void_fraction"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 8
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_armand_void_fraction"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 9
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_lockhart_martinelli_void_fraction"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 10
               CALL STATIC "rm_fluidtwophase_martinelli_parameter"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 11
               CALL STATIC "rm_fluidtwophase_chisholm_liquid_multiplier"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 12
               CALL STATIC "rm_fluidtwophase_chisholm_gas_multiplier"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 13
               CALL STATIC "rm_fluidtwophase_lockhart_martinelli_gradient"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                         BY VALUE XV (3)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 14
               CALL STATIC "rm_fluidtwophase_equilibrium_quality"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                         BY VALUE XV (3)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 15
               CALL STATIC "rm_fluidtwophase_two_phase_froude_number"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                         BY VALUE XV (3)
                         BY VALUE XV (4)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 16
               CALL STATIC "rm_fluidtwophase_two_phase_weber_number"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                         BY VALUE XV (3)
                         BY VALUE XV (4)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 17
               CALL STATIC "rm_fluidtwophase_friction_gradient"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                         BY VALUE XV (3)
                         BY VALUE XV (4)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 18
               CALL STATIC "rm_fluidtwophase_muller_steinhagen_heck_gradient"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                         BY VALUE XV (3)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 19
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_superficial_gas_velocity"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                         BY VALUE XV (6)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 20
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_superficial_liquid_velocity"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                         BY VALUE XV (6)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 21
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_slip_quality"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                         BY VALUE XV (6)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 22
               MOVE 3 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_slip_ratio"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                         BY REFERENCE RM-PHASES
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 23
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_friedel_multiplier"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                         BY VALUE XV (6)
                         BY VALUE XV (7)
                         BY VALUE XV (8)
                         BY VALUE XV (9)
                         BY VALUE XV (10)
                         BY VALUE XV (11)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 24
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_void_weighted_density"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 25
               MOVE 3 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_momentum_density"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                         BY REFERENCE RM-PHASES
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 26
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_hydrostatic_gradient"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                         BY VALUE XV (6)
                         BY VALUE XV (7)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 27
               MOVE 3 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_gas_velocity"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                         BY REFERENCE RM-PHASES
                         BY VALUE XV (7)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 28
               MOVE 3 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_liquid_velocity"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                         BY REFERENCE RM-PHASES
                         BY VALUE XV (7)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 29
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_drift_flux_void_fraction"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                         BY VALUE XV (6)
                         BY VALUE XV (7)
                         BY VALUE XV (8)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 30
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_rouhani_axelsson_void_fraction"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                         BY VALUE XV (6)
                         BY VALUE XV (7)
                         BY VALUE XV (8)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 31
               CALL STATIC "rm_fluidtwophase_chisholm_b_coefficient"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 32
               CALL STATIC "rm_fluidtwophase_chisholm_b_multiplier"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                         BY VALUE XV (3)
                         BY VALUE XV (4)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 33
               CALL STATIC "rm_fluidtwophase_chisholm_b_gradient"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                         BY VALUE XV (3)
                         BY VALUE XV (4)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 34
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_drift_flux_quality"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                         BY VALUE XV (6)
                         BY VALUE XV (7)
                         BY VALUE XV (8)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 35
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_total_superficial_velocity"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                         BY VALUE XV (6)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 36
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_fauske_void_fraction"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 37
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_huq_loth_void_fraction"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 38
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_baroczy_void_fraction"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 39
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_gronnerud_multiplier"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                         BY VALUE XV (6)
                         BY VALUE XV (7)
                         BY VALUE XV (8)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 40
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_gronnerud_gradient"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                         BY VALUE XV (6)
                         BY VALUE XV (7)
                         BY VALUE XV (8)
                         BY VALUE XV (9)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 41
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_gregory_scott_void_fraction"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 42
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                         BY VALUE XV (6)
                         BY VALUE XV (7)
                         BY VALUE XV (8)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 43
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_dix_void_fraction"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                         BY VALUE XV (6)
                         BY VALUE XV (7)
                         BY VALUE XV (8)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 44
               MOVE 2 TO PK
               PERFORM LOAD-PHASES
               CALL STATIC "rm_fluidtwophase_rouhani_axelsson_2_void_fraction"
                   USING BY VALUE XV (1)
                         BY REFERENCE RM-PHASES
                         BY VALUE XV (6)
                         BY VALUE XV (7)
                         BY VALUE XV (8)
                         BY VALUE XV (9)
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 45
               MOVE 4 TO PK
               PERFORM LOAD-PHASES
               MOVE 10 TO PK
               PERFORM LOAD-PHASES-OUT
               CALL STATIC "rm_fluidtwophase_acceleration_pressure_change"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                         BY VALUE XV (3)
                         BY REFERENCE RM-PHASES
                         BY VALUE XV (8)
                         BY VALUE XV (9)
                         BY REFERENCE PHASES-OUT
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 46
               MOVE 3 TO PK
               PERFORM LOAD-PHASES
               MOVE 8 TO PK
               PERFORM LOAD-PHASES-OUT
               CALL STATIC "rm_fluidtwophase_homogeneous_acceleration_pressure_change"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                         BY REFERENCE RM-PHASES
                         BY VALUE XV (7)
                         BY REFERENCE PHASES-OUT
                        BY REFERENCE OUT-D
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 47
               CALL STATIC "rm_fluidtwophase_thom_void_fraction"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                         BY REFERENCE OUT-D
                         BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 48
               CALL STATIC "rm_fluidtwophase_thom_boiling_superheat"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                         BY REFERENCE OUT-D
                         BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 49
               CALL STATIC "rm_fluidtwophase_cooper_pool_boiling_htc"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                         BY VALUE XV (3)
                         BY VALUE XV (4)
                         BY REFERENCE OUT-D
                         BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 50
               CALL STATIC "rm_fluidtwophase_chen_enhancement_factor"
                   USING BY VALUE XV (1)
                         BY REFERENCE OUT-D
                         BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 51
               CALL STATIC "rm_fluidtwophase_chen_suppression_factor"
                   USING BY VALUE XV (1)
                         BY REFERENCE OUT-D
                         BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 52
               CALL STATIC "rm_fluidtwophase_nusselt_vertical_condensation_htc"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                         BY VALUE XV (3)
                         BY VALUE XV (4)
                         BY VALUE XV (5)
                         BY VALUE XV (6)
                         BY VALUE XV (7)
                         BY VALUE XV (8)
                         BY REFERENCE OUT-D
                         BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 53
               CALL STATIC "rm_fluidtwophase_shah_condensation_htc"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                         BY VALUE XV (3)
                         BY REFERENCE OUT-D
                         BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 54
               CALL STATIC "rm_fluidtwophase_critical_pressure_ratio_leung"
                   USING BY VALUE XV (1)
                         BY REFERENCE OUT-D
                         BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 55
               CALL STATIC "rm_fluidtwophase_critical_mass_flux_leung"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                         BY VALUE XV (3)
                         BY REFERENCE OUT-D
                         BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 56
               CALL STATIC "rm_fluidtwophase_critical_slip_ratio_fauske"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                         BY REFERENCE OUT-D
                         BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 57
               CALL STATIC "rm_fluidtwophase_critical_slip_ratio_moody"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                         BY REFERENCE OUT-D
                         BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 58
               CALL STATIC "rm_fluidtwophase_fitting_multiplier_homogeneous"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                         BY VALUE XV (3)
                         BY REFERENCE OUT-D
                         BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 59
               CALL STATIC "rm_fluidtwophase_fitting_multiplier_chisholm"
                   USING BY VALUE XV (1)
                         BY VALUE XV (2)
                         BY VALUE XV (3)
                         BY VALUE XV (4)
                         BY REFERENCE OUT-D
                         BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN OTHER
               MOVE -1 TO RM-STATUS
           END-EVALUATE.

       CALL-F32.
           EVALUATE FUNC-NO
             WHEN 0
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_homogeneous_void_fraction_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 1
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_homogeneous_density_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 2
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_mcadams_viscosity_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 3
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_lockhart_martinelli_xtt_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 4
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_slip_void_fraction_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                         BY VALUE RM-F32-VALUE (6)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 5
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_zivi_void_fraction_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 6
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_chisholm_void_fraction_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 7
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_smith_void_fraction_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 8
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_armand_void_fraction_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 9
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_lockhart_martinelli_void_fraction_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 10
               CALL STATIC "rm_fluidtwophase_martinelli_parameter_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 11
               CALL STATIC "rm_fluidtwophase_chisholm_liquid_multiplier_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 12
               CALL STATIC "rm_fluidtwophase_chisholm_gas_multiplier_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 13
               CALL STATIC "rm_fluidtwophase_lockhart_martinelli_gradient_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                         BY VALUE RM-F32-VALUE (3)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 14
               CALL STATIC "rm_fluidtwophase_equilibrium_quality_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                         BY VALUE RM-F32-VALUE (3)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 15
               CALL STATIC "rm_fluidtwophase_two_phase_froude_number_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                         BY VALUE RM-F32-VALUE (3)
                         BY VALUE RM-F32-VALUE (4)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 16
               CALL STATIC "rm_fluidtwophase_two_phase_weber_number_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                         BY VALUE RM-F32-VALUE (3)
                         BY VALUE RM-F32-VALUE (4)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 17
               CALL STATIC "rm_fluidtwophase_friction_gradient_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                         BY VALUE RM-F32-VALUE (3)
                         BY VALUE RM-F32-VALUE (4)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 18
               CALL STATIC "rm_fluidtwophase_muller_steinhagen_heck_gradient_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                         BY VALUE RM-F32-VALUE (3)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 19
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_superficial_gas_velocity_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                         BY VALUE RM-F32-VALUE (6)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 20
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_superficial_liquid_velocity_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                         BY VALUE RM-F32-VALUE (6)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 21
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_slip_quality_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                         BY VALUE RM-F32-VALUE (6)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 22
               MOVE 3 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_slip_ratio_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                         BY REFERENCE RM-PHASES-F32
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 23
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_friedel_multiplier_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                         BY VALUE RM-F32-VALUE (6)
                         BY VALUE RM-F32-VALUE (7)
                         BY VALUE RM-F32-VALUE (8)
                         BY VALUE RM-F32-VALUE (9)
                         BY VALUE RM-F32-VALUE (10)
                         BY VALUE RM-F32-VALUE (11)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 24
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_void_weighted_density_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 25
               MOVE 3 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_momentum_density_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                         BY REFERENCE RM-PHASES-F32
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 26
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_hydrostatic_gradient_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                         BY VALUE RM-F32-VALUE (6)
                         BY VALUE RM-F32-VALUE (7)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 27
               MOVE 3 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_gas_velocity_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                         BY REFERENCE RM-PHASES-F32
                         BY VALUE RM-F32-VALUE (7)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 28
               MOVE 3 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_liquid_velocity_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                         BY REFERENCE RM-PHASES-F32
                         BY VALUE RM-F32-VALUE (7)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 29
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_drift_flux_void_fraction_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                         BY VALUE RM-F32-VALUE (6)
                         BY VALUE RM-F32-VALUE (7)
                         BY VALUE RM-F32-VALUE (8)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 30
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_rouhani_axelsson_void_fraction_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                         BY VALUE RM-F32-VALUE (6)
                         BY VALUE RM-F32-VALUE (7)
                         BY VALUE RM-F32-VALUE (8)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 31
               CALL STATIC "rm_fluidtwophase_chisholm_b_coefficient_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 32
               CALL STATIC "rm_fluidtwophase_chisholm_b_multiplier_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                         BY VALUE RM-F32-VALUE (3)
                         BY VALUE RM-F32-VALUE (4)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 33
               CALL STATIC "rm_fluidtwophase_chisholm_b_gradient_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                         BY VALUE RM-F32-VALUE (3)
                         BY VALUE RM-F32-VALUE (4)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 34
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_drift_flux_quality_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                         BY VALUE RM-F32-VALUE (6)
                         BY VALUE RM-F32-VALUE (7)
                         BY VALUE RM-F32-VALUE (8)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 35
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_total_superficial_velocity_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                         BY VALUE RM-F32-VALUE (6)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 36
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_fauske_void_fraction_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 37
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_huq_loth_void_fraction_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 38
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_baroczy_void_fraction_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 39
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_gronnerud_multiplier_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                         BY VALUE RM-F32-VALUE (6)
                         BY VALUE RM-F32-VALUE (7)
                         BY VALUE RM-F32-VALUE (8)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 40
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_gronnerud_gradient_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                         BY VALUE RM-F32-VALUE (6)
                         BY VALUE RM-F32-VALUE (7)
                         BY VALUE RM-F32-VALUE (8)
                         BY VALUE RM-F32-VALUE (9)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 41
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_gregory_scott_void_fraction_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 42
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_nicklin_wilkes_davidson_void_fraction_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                         BY VALUE RM-F32-VALUE (6)
                         BY VALUE RM-F32-VALUE (7)
                         BY VALUE RM-F32-VALUE (8)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 43
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_dix_void_fraction_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                         BY VALUE RM-F32-VALUE (6)
                         BY VALUE RM-F32-VALUE (7)
                         BY VALUE RM-F32-VALUE (8)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 44
               MOVE 2 TO PK
               PERFORM LOAD-PHASES-F32
               CALL STATIC "rm_fluidtwophase_rouhani_axelsson_2_void_fraction_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE RM-PHASES-F32
                         BY VALUE RM-F32-VALUE (6)
                         BY VALUE RM-F32-VALUE (7)
                         BY VALUE RM-F32-VALUE (8)
                         BY VALUE RM-F32-VALUE (9)
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 45
               MOVE 4 TO PK
               PERFORM LOAD-PHASES-F32
               MOVE 10 TO PK
               PERFORM LOAD-PHASES-OUT-F32
               CALL STATIC "rm_fluidtwophase_acceleration_pressure_change_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                         BY VALUE RM-F32-VALUE (3)
                         BY REFERENCE RM-PHASES-F32
                         BY VALUE RM-F32-VALUE (8)
                         BY VALUE RM-F32-VALUE (9)
                         BY REFERENCE PHASES-OUT-F32
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 46
               MOVE 3 TO PK
               PERFORM LOAD-PHASES-F32
               MOVE 8 TO PK
               PERFORM LOAD-PHASES-OUT-F32
               CALL STATIC "rm_fluidtwophase_homogeneous_acceleration_pressure_change_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                         BY REFERENCE RM-PHASES-F32
                         BY VALUE RM-F32-VALUE (7)
                         BY REFERENCE PHASES-OUT-F32
                        BY REFERENCE OUT-F32
                        BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 47
               CALL STATIC "rm_fluidtwophase_thom_void_fraction_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                         BY REFERENCE OUT-F32
                         BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 48
               CALL STATIC "rm_fluidtwophase_thom_boiling_superheat_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                         BY REFERENCE OUT-F32
                         BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 49
               CALL STATIC "rm_fluidtwophase_cooper_pool_boiling_htc_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                         BY VALUE RM-F32-VALUE (3)
                         BY VALUE RM-F32-VALUE (4)
                         BY REFERENCE OUT-F32
                         BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 50
               CALL STATIC "rm_fluidtwophase_chen_enhancement_factor_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE OUT-F32
                         BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 51
               CALL STATIC "rm_fluidtwophase_chen_suppression_factor_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE OUT-F32
                         BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 52
               CALL STATIC "rm_fluidtwophase_nusselt_vertical_condensation_htc_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                         BY VALUE RM-F32-VALUE (3)
                         BY VALUE RM-F32-VALUE (4)
                         BY VALUE RM-F32-VALUE (5)
                         BY VALUE RM-F32-VALUE (6)
                         BY VALUE RM-F32-VALUE (7)
                         BY VALUE RM-F32-VALUE (8)
                         BY REFERENCE OUT-F32
                         BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 53
               CALL STATIC "rm_fluidtwophase_shah_condensation_htc_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                         BY VALUE RM-F32-VALUE (3)
                         BY REFERENCE OUT-F32
                         BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 54
               CALL STATIC "rm_fluidtwophase_critical_pressure_ratio_leung_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY REFERENCE OUT-F32
                         BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 55
               CALL STATIC "rm_fluidtwophase_critical_mass_flux_leung_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                         BY VALUE RM-F32-VALUE (3)
                         BY REFERENCE OUT-F32
                         BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 56
               CALL STATIC "rm_fluidtwophase_critical_slip_ratio_fauske_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                         BY REFERENCE OUT-F32
                         BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 57
               CALL STATIC "rm_fluidtwophase_critical_slip_ratio_moody_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                         BY REFERENCE OUT-F32
                         BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 58
               CALL STATIC "rm_fluidtwophase_fitting_multiplier_homogeneous_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                         BY VALUE RM-F32-VALUE (3)
                         BY REFERENCE OUT-F32
                         BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN 59
               CALL STATIC "rm_fluidtwophase_fitting_multiplier_chisholm_f32"
                   USING BY VALUE RM-F32-VALUE (1)
                         BY VALUE RM-F32-VALUE (2)
                         BY VALUE RM-F32-VALUE (3)
                         BY VALUE RM-F32-VALUE (4)
                         BY REFERENCE OUT-F32
                         BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
               END-CALL
             WHEN OTHER
               MOVE -1 TO RM-STATUS
           END-EVALUATE.
