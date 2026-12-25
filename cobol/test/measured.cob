      *> Tests of the -U calls (numbers with an uncertainty). Every row of
      *> the reference table (file named by the environment variable
      *> RICEMATH_UNCERTAIN_REFERENCE) is called through RM-U-CALL, then the
      *> plain compatibility, the deviation edges, the limits, the seams and
      *> the unavailable outputs are checked. The C _propagate exports do
      *> the work.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MEASURED.
       ENVIRONMENT DIVISION.
       INPUT-OUTPUT SECTION.
       FILE-CONTROL.
           SELECT REF-FILE ASSIGN TO "RICEMATH_UNCERTAIN_REFERENCE"
               ORGANIZATION IS LINE SEQUENTIAL.
       DATA DIVISION.
       FILE SECTION.
       FD REF-FILE.
       01 REF-LINE         PIC X(4096).
       WORKING-STORAGE SECTION.
       COPY RMTWOPH.
       COPY RMTWOPHU.
       01 FAILURES         BINARY-LONG VALUE 0.
       01 CHECKS           BINARY-LONG VALUE 0.
       01 ROWS             BINARY-LONG VALUE 0.
       01 SHOW             PIC Z(8)9.
       01 SHOW-2           PIC Z(8)9.
       01 SHOW-3           PIC Z(8)9.
       01 CK-OK            PIC X.
       01 CK-WHAT          PIC X(70).
       01 AT-END-FLAG      PIC X VALUE "N".
       01 TAB              PIC X VALUE X"09".
       01 LINE-POS         BINARY-LONG.
       01 FIELD-TEXT       PIC X(128).
       01 REF-NAME         PIC X(40).
       01 REF-N            BINARY-LONG.
       01 REF-TABLE.
          05 REF-NUM       COMP-2 OCCURS 40 TIMES.
       01 K                BINARY-LONG.
       01 J                BINARY-LONG.
       01 KJ               BINARY-LONG.
       01 NEAR-A           COMP-2.
       01 NEAR-B           COMP-2.
       01 NEAR-REL         COMP-2.
       01 NEAR-FLOOR       COMP-2.
       01 NEAR-SCALE       COMP-2.
       01 NEAR-DIFF        COMP-2.
       01 EXPECTED         COMP-2.
       01 ACC              COMP-2.
       01 TERMS.
          05 TERM          COMP-2 OCCURS 16 TIMES.
       01 PUT-K            BINARY-LONG.
       01 PUT-V            COMP-2.
       01 PUT-S            COMP-2.
       01 UNTOUCHED        COMP-2 VALUE -12345.
       01 NAN-BITS         BINARY-DOUBLE UNSIGNED VALUE 9221120237041090560.
       01 NAN-VALUE REDEFINES NAN-BITS COMP-2.
       01 INF-BITS         BINARY-DOUBLE UNSIGNED VALUE 9218868437227405312.
       01 INF-VALUE REDEFINES INF-BITS COMP-2.
       01 NEGZ-BITS        BINARY-DOUBLE UNSIGNED VALUE 9223372036854775808.
       01 NEGZ-VALUE REDEFINES NEGZ-BITS COMP-2.
       01 STD-VALUE        COMP-2.
       01 STD-SAVE         COMP-2.
       01 VALUE-SAVE       COMP-2.
       01 STATUS-SAVE      BINARY-LONG.
       01 FIELD-SAVE       PIC X(32).
       01 REASON-SAVE      PIC X(128).
       01 PLAIN-OUT        COMP-2.
       01 PLAIN-PHASES.
          05 PLAIN-FIELD   COMP-2 OCCURS 4 TIMES.
       01 PLAIN-X          COMP-2.
       01 TALLY-COUNT      BINARY-LONG.
       PROCEDURE DIVISION.
       MAIN-PARA.
           PERFORM REFERENCE-ROWS
           PERFORM PLAIN-COMPATIBILITY
           PERFORM DEVIATION-EDGES
           PERFORM LIMITS-AND-ERRORS
           PERFORM SEAMS
           PERFORM UNAVAILABLE-OUTPUTS
           PERFORM CHAIN-B-FUNCTIONS
           MOVE ROWS TO SHOW
           MOVE CHECKS TO SHOW-2
           MOVE FAILURES TO SHOW-3
           DISPLAY "measured: " FUNCTION TRIM (SHOW) " reference rows, "
               FUNCTION TRIM (SHOW-2) " checks, "
               FUNCTION TRIM (SHOW-3) " failures"
           IF ROWS < 50
               DISPLAY "too few reference rows"
               MOVE 1 TO RETURN-CODE
               STOP RUN
           END-IF
           IF FAILURES > 0
               MOVE 1 TO RETURN-CODE
           ELSE
               DISPLAY "measured: all checks passed"
           END-IF
           STOP RUN.

       CHECK.
           ADD 1 TO CHECKS
           IF CK-OK NOT = "Y"
               ADD 1 TO FAILURES
               IF FAILURES <= 20
                   DISPLAY "FAIL: " FUNCTION TRIM (CK-WHAT)
               END-IF
           END-IF.

      *> CK-OK = "Y" when NEAR-A is within NEAR-REL * max(|B|, floor) of B.
       NEAR.
           COMPUTE NEAR-SCALE = FUNCTION ABS (NEAR-B)
           IF NEAR-SCALE < NEAR-FLOOR
               MOVE NEAR-FLOOR TO NEAR-SCALE
           END-IF
           COMPUTE NEAR-DIFF = FUNCTION ABS (NEAR-A - NEAR-B)
           MOVE "N" TO CK-OK
           IF NEAR-DIFF <= NEAR-REL * NEAR-SCALE
               MOVE "Y" TO CK-OK
           END-IF.

       FRESH.
           MOVE UNTOUCHED TO RM-U-OUT-VALUE
           MOVE UNTOUCHED TO RM-U-OUT-STD-DEV
           MOVE -1 TO RM-U-OUT-NOTE
           MOVE 0 TO RM-U-USE-CORR.

       PUT-INPUT.
           MOVE PUT-V TO RM-U-VALUE (PUT-K)
           MOVE PUT-S TO RM-U-STD-DEV (PUT-K).

      *> Inputs 2 to 5 of the five-input void fraction functions: exact phases.
       EXACT-PHASES.
           MOVE 2 TO PUT-K
           MOVE 1000.0 TO PUT-V
           MOVE 0 TO PUT-S
           PERFORM PUT-INPUT
           MOVE 3 TO PUT-K
           MOVE 1.2 TO PUT-V
           PERFORM PUT-INPUT
           MOVE 4 TO PUT-K
           MOVE 0.001 TO PUT-V
           PERFORM PUT-INPUT
           MOVE 5 TO PUT-K
           MOVE 0.000018 TO PUT-V
           PERFORM PUT-INPUT.

       ZIVI-CALL.
           MOVE "zivi_void_fraction" TO RM-U-NAME
           MOVE 5 TO RM-U-N
           PERFORM FRESH
           MOVE 1 TO PUT-K
           MOVE PLAIN-X TO PUT-V
           MOVE STD-VALUE TO PUT-S
           PERFORM PUT-INPUT
           PERFORM EXACT-PHASES
           PERFORM RM-U-CALL
           PERFORM RM-U-NOTE-SPLIT.

      *> Parse the next tab-delimited field of REF-LINE into FIELD-TEXT.
       NEXT-FIELD.
           MOVE SPACES TO FIELD-TEXT
           UNSTRING REF-LINE DELIMITED BY TAB OR LOW-VALUE
               INTO FIELD-TEXT
               WITH POINTER LINE-POS
           END-UNSTRING.

       REFERENCE-ROWS.
           OPEN INPUT REF-FILE
           PERFORM UNTIL AT-END-FLAG = "Y"
               READ REF-FILE
                   AT END MOVE "Y" TO AT-END-FLAG
                   NOT AT END PERFORM ONE-ROW
               END-READ
           END-PERFORM
           CLOSE REF-FILE.

       ONE-ROW.
           IF REF-LINE (1:1) = "#" OR REF-LINE = SPACES
               EXIT PARAGRAPH
           END-IF
           MOVE 1 TO LINE-POS
           PERFORM NEXT-FIELD
           MOVE FIELD-TEXT TO REF-NAME
           PERFORM NEXT-FIELD
           COMPUTE REF-N = FUNCTION NUMVAL (FIELD-TEXT)
           COMPUTE KJ = 2 * REF-N + 1
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > KJ
               PERFORM NEXT-FIELD
               COMPUTE REF-NUM (K) = FUNCTION NUMVAL-F (FIELD-TEXT)
           END-PERFORM
           ADD 1 TO ROWS
           MOVE REF-NAME TO RM-U-NAME
           MOVE REF-N TO RM-U-N
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > REF-N
               MOVE REF-NUM (K) TO RM-U-VALUE (K)
               COMPUTE NEAR-SCALE = FUNCTION ABS (REF-NUM (K))
               IF NEAR-SCALE < 0.001
                   MOVE 0.001 TO NEAR-SCALE
               END-IF
               COMPUTE RM-U-STD-DEV (K) = 0.0000001 * NEAR-SCALE
           END-PERFORM
      *> Independent inputs: corr omitted.
           PERFORM FRESH
           PERFORM RM-U-CALL
           MOVE "N" TO CK-OK
           IF RM-STATUS = 0
               MOVE "Y" TO CK-OK
           END-IF
           MOVE SPACES TO CK-WHAT
           STRING REF-NAME DELIMITED BY SPACE ": status"
               DELIMITED BY SIZE INTO CK-WHAT
           PERFORM CHECK
           IF RM-STATUS NOT = 0
               EXIT PARAGRAPH
           END-IF
           MOVE RM-U-OUT-VALUE TO VALUE-SAVE
           MOVE RM-U-OUT-STD-DEV TO STD-SAVE
           MOVE RM-U-OUT-NOTE TO STATUS-SAVE
           MOVE RM-U-OUT-VALUE TO NEAR-A
           COMPUTE K = REF-N + 1
           MOVE REF-NUM (K) TO NEAR-B
           MOVE 0.000000001 TO NEAR-REL
           MOVE 1.0E-300 TO NEAR-FLOOR
           PERFORM NEAR
           MOVE SPACES TO CK-WHAT
           STRING REF-NAME DELIMITED BY SPACE ": value"
               DELIMITED BY SIZE INTO CK-WHAT
           PERFORM CHECK
           MOVE 0 TO ACC
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > REF-N
               MOVE RM-U-GRAD (K) TO NEAR-A
               COMPUTE KJ = REF-N + 1 + K
               MOVE REF-NUM (KJ) TO NEAR-B
               MOVE 0.000001 TO NEAR-REL
               MOVE 0.001 TO NEAR-FLOOR
               PERFORM NEAR
               MOVE SPACES TO CK-WHAT
               STRING REF-NAME DELIMITED BY SPACE ": gradient"
                   DELIMITED BY SIZE INTO CK-WHAT
               PERFORM CHECK
               COMPUTE NEAR-DIFF = RM-U-GRAD (K) * RM-U-STD-DEV (K)
               COMPUTE ACC = ACC + NEAR-DIFF * NEAR-DIFF
           END-PERFORM
           IF RM-U-OUT-NOTE = 0
               COMPUTE EXPECTED = FUNCTION SQRT (ACC)
               MOVE RM-U-OUT-STD-DEV TO NEAR-A
               MOVE EXPECTED TO NEAR-B
               MOVE 0.000001 TO NEAR-REL
               MOVE 1.0E-300 TO NEAR-FLOOR
               PERFORM NEAR
               MOVE SPACES TO CK-WHAT
               STRING REF-NAME DELIMITED BY SPACE ": std_dev"
                   DELIMITED BY SIZE INTO CK-WHAT
               PERFORM CHECK
           END-IF
      *> An explicit identity matrix means the same as no matrix.
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > REF-N * REF-N
               MOVE 0 TO RM-U-CORR (K)
           END-PERFORM
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > REF-N
               COMPUTE KJ = (K - 1) * REF-N + K
               MOVE 1 TO RM-U-CORR (KJ)
           END-PERFORM
           PERFORM FRESH
           MOVE 1 TO RM-U-USE-CORR
           PERFORM RM-U-CALL
           MOVE "N" TO CK-OK
           IF RM-STATUS = 0 AND RM-U-OUT-STD-DEV = STD-SAVE
                   AND RM-U-OUT-VALUE = VALUE-SAVE
               MOVE "Y" TO CK-OK
           END-IF
           MOVE SPACES TO CK-WHAT
           STRING REF-NAME DELIMITED BY SPACE ": identity equals none"
               DELIMITED BY SIZE INTO CK-WHAT
           PERFORM CHECK
      *> A correlation of 0.3 between every pair: sqrt(g' C g).
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > REF-N * REF-N
               MOVE 0.3 TO RM-U-CORR (K)
           END-PERFORM
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > REF-N
               COMPUTE KJ = (K - 1) * REF-N + K
               MOVE 1 TO RM-U-CORR (KJ)
           END-PERFORM
           PERFORM FRESH
           MOVE 1 TO RM-U-USE-CORR
           PERFORM RM-U-CALL
           IF RM-STATUS = 0 AND RM-U-OUT-NOTE = 0
               MOVE 0 TO NEAR-SCALE
               PERFORM VARYING K FROM 1 BY 1 UNTIL K > REF-N
      *> A gradient of -0 or a product near zero counts as zero.
                   IF RM-U-GRAD (K) < 1.0E-250
                           AND RM-U-GRAD (K) > -1.0E-250
                       MOVE 0 TO TERM (K)
                   ELSE
                       COMPUTE TERM (K)
                           = RM-U-GRAD (K) * RM-U-STD-DEV (K)
                   END-IF
                   IF FUNCTION ABS (TERM (K)) > NEAR-SCALE
                       COMPUTE NEAR-SCALE = FUNCTION ABS (TERM (K))
                   END-IF
               END-PERFORM
               PERFORM VARYING K FROM 1 BY 1 UNTIL K > REF-N
                   COMPUTE TERM (K) = TERM (K) / NEAR-SCALE
               END-PERFORM
               MOVE 0 TO ACC
               PERFORM VARYING K FROM 1 BY 1 UNTIL K > REF-N
                   PERFORM VARYING J FROM 1 BY 1 UNTIL J > REF-N
                       COMPUTE KJ = (K - 1) * REF-N + J
                       COMPUTE NEAR-DIFF = TERM (K) * TERM (J)
                       COMPUTE ACC = ACC + NEAR-DIFF * RM-U-CORR (KJ)
                   END-PERFORM
               END-PERFORM
               COMPUTE EXPECTED = NEAR-SCALE * FUNCTION SQRT (ACC)
      *> Cancellation: compare to the largest term, not to the result.
               MOVE NEAR-SCALE TO NEAR-FLOOR
               MOVE RM-U-OUT-STD-DEV TO NEAR-A
               MOVE EXPECTED TO NEAR-B
               MOVE 0.000001 TO NEAR-REL
               PERFORM NEAR
               MOVE SPACES TO CK-WHAT
               STRING REF-NAME DELIMITED BY SPACE ": correlated std_dev"
                   DELIMITED BY SIZE INTO CK-WHAT
               PERFORM CHECK
           END-IF
      *> Exact inputs: the same value and zero deviation.
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > REF-N
               MOVE 0 TO RM-U-STD-DEV (K)
           END-PERFORM
           PERFORM FRESH
           PERFORM RM-U-CALL
           IF RM-STATUS = 0
               MOVE "N" TO CK-OK
               IF RM-U-OUT-VALUE = VALUE-SAVE AND RM-U-OUT-STD-DEV = 0
                   MOVE "Y" TO CK-OK
               END-IF
               MOVE SPACES TO CK-WHAT
               STRING REF-NAME DELIMITED BY SPACE ": exact inputs"
                   DELIMITED BY SIZE INTO CK-WHAT
               PERFORM CHECK
           END-IF.

      *> The nominal value of a -U call has the bits of the plain result.
       PLAIN-COMPATIBILITY.
           MOVE 1000.0 TO PLAIN-FIELD (1)
           MOVE 1.2 TO PLAIN-FIELD (2)
           MOVE 0.001 TO PLAIN-FIELD (3)
           MOVE 0.000018 TO PLAIN-FIELD (4)
           MOVE 0.3 TO PLAIN-X
           CALL STATIC "rm_fluidtwophase_zivi_void_fraction"
               USING BY VALUE PLAIN-X
                     BY REFERENCE PLAIN-PHASES
                     BY REFERENCE PLAIN-OUT
                     BY VALUE 0
               RETURNING RM-STATUS
           END-CALL
           MOVE "N" TO CK-OK
           IF RM-STATUS = 0
               MOVE "Y" TO CK-OK
           END-IF
           MOVE "plain call status" TO CK-WHAT
           PERFORM CHECK
           MOVE 0.01 TO STD-VALUE
           PERFORM ZIVI-CALL
           MOVE "N" TO CK-OK
           IF RM-STATUS = 0 AND RM-U-OUT-VALUE = PLAIN-OUT
               MOVE "Y" TO CK-OK
           END-IF
           MOVE "-U nominal equals plain" TO CK-WHAT
           PERFORM CHECK.

       DEVIATION-EDGES.
           MOVE "martinelli_parameter" TO RM-U-NAME
           MOVE 2 TO RM-U-N
           PERFORM BAD-DEVIATION-CALL
           PERFORM EXACT-AND-CORR-EDGES.

       BAD-DEVIATION-CALL.
           PERFORM VARYING KJ FROM 1 BY 1 UNTIL KJ > 3
               PERFORM FRESH
               MOVE 1 TO PUT-K
               MOVE 10.0 TO PUT-V
               EVALUATE KJ
                   WHEN 1 MOVE -1 TO PUT-S
                   WHEN 2 MOVE NAN-VALUE TO PUT-S
                   WHEN 3 MOVE INF-VALUE TO PUT-S
               END-EVALUATE
               PERFORM PUT-INPUT
               MOVE 2 TO PUT-K
               MOVE 5.0 TO PUT-V
               MOVE 0 TO PUT-S
               PERFORM PUT-INPUT
               PERFORM RM-U-CALL
               MOVE "N" TO CK-OK
               IF RM-STATUS = 1 + 256 * 2
                       AND RM-DETAIL-FIELD (1:7) = "std_dev"
                       AND RM-U-OUT-VALUE = UNTOUCHED
                       AND RM-U-OUT-NOTE = -1
                   MOVE "Y" TO CK-OK
               END-IF
               MOVE "bad std_dev: invalid, names std_dev, no output"
                   TO CK-WHAT
               PERFORM CHECK
           END-PERFORM
           .

       EXACT-AND-CORR-EDGES.
      *> Negative zero is a valid exact deviation.
           PERFORM FRESH
           MOVE 1 TO PUT-K
           MOVE 10.0 TO PUT-V
           MOVE NEGZ-VALUE TO PUT-S
           PERFORM PUT-INPUT
           MOVE 2 TO PUT-K
           MOVE 5.0 TO PUT-V
           MOVE 0 TO PUT-S
           PERFORM PUT-INPUT
           PERFORM RM-U-CALL
           MOVE "N" TO CK-OK
           IF RM-STATUS = 0 AND RM-U-OUT-STD-DEV = 0
               MOVE "Y" TO CK-OK
           END-IF
           MOVE "negative zero deviation is exact" TO CK-WHAT
           PERFORM CHECK
      *> A matrix of zeros is not a correlation matrix.
           PERFORM FRESH
           MOVE 1 TO PUT-K
           MOVE 10.0 TO PUT-V
           MOVE 1.0 TO PUT-S
           PERFORM PUT-INPUT
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 4
               MOVE 0 TO RM-U-CORR (K)
           END-PERFORM
           MOVE 1 TO RM-U-USE-CORR
           PERFORM RM-U-CALL
           MOVE "N" TO CK-OK
           IF RM-STATUS NOT = 0
                   AND RM-DETAIL-FIELD (1:4) = "corr"
               MOVE "Y" TO CK-OK
           END-IF
           MOVE "bad corr names corr" TO CK-WHAT
           PERFORM CHECK
      *> An exact input contributes nothing: only the second has a deviation.
           PERFORM FRESH
           MOVE 0 TO RM-U-STD-DEV (1)
           MOVE 0.2 TO RM-U-STD-DEV (2)
           MOVE 5.0 TO RM-U-VALUE (2)
           PERFORM RM-U-CALL
           COMPUTE EXPECTED = FUNCTION ABS (RM-U-GRAD (2)) * 0.2
           MOVE RM-U-OUT-STD-DEV TO NEAR-A
           MOVE EXPECTED TO NEAR-B
           MOVE 0.000000001 TO NEAR-REL
           MOVE 1.0E-300 TO NEAR-FLOOR
           PERFORM NEAR
           MOVE "exact input contributes nothing" TO CK-WHAT
           PERFORM CHECK.

       LIMITS-AND-ERRORS.
      *> x = 1 with a deviation crosses the limit: complete result, near_limit.
           MOVE 1.0 TO PLAIN-X
           MOVE 0.01 TO STD-VALUE
           PERFORM ZIVI-CALL
           MOVE "N" TO CK-OK
           IF RM-STATUS = 0 AND RM-U-NOTE-KIND = 1
                   AND RM-U-NOTE-INPUT = 1
               MOVE "Y" TO CK-OK
           END-IF
           MOVE "near limit: status 0, near_limit names x" TO CK-WHAT
           PERFORM CHECK
           PERFORM RM-U-NOTE-TEXT
           MOVE 0 TO TALLY-COUNT
           INSPECT RM-U-TEXT TALLYING TALLY-COUNT FOR ALL "near_limit"
           MOVE "N" TO CK-OK
           IF TALLY-COUNT > 0
               MOVE "Y" TO CK-OK
           END-IF
           MOVE "note text says near_limit" TO CK-WHAT
           PERFORM CHECK
           MOVE "N" TO CK-OK
           IF RM-U-OUT-VALUE NOT = UNTOUCHED
                   AND RM-U-GRAD (1) NOT = 0
               MOVE "Y" TO CK-OK
           END-IF
           MOVE "near limit result is complete" TO CK-WHAT
           PERFORM CHECK
      *> x = 1.5 is invalid: the status and the field of the plain call.
           MOVE 1.5 TO PLAIN-X
           MOVE 1000.0 TO PLAIN-FIELD (1)
           MOVE 1.2 TO PLAIN-FIELD (2)
           MOVE 0.001 TO PLAIN-FIELD (3)
           MOVE 0.000018 TO PLAIN-FIELD (4)
           CALL STATIC "rm_fluidtwophase_zivi_void_fraction"
               USING BY VALUE PLAIN-X
                     BY REFERENCE PLAIN-PHASES
                     BY REFERENCE PLAIN-OUT
                     BY REFERENCE RM-ERROR-DETAIL
               RETURNING RM-STATUS
           END-CALL
           MOVE RM-STATUS TO STATUS-SAVE
           MOVE RM-DETAIL-FIELD TO FIELD-SAVE
           MOVE RM-DETAIL-REASON TO REASON-SAVE
           PERFORM ZIVI-CALL
           MOVE "N" TO CK-OK
           IF RM-STATUS = STATUS-SAVE AND RM-STATUS NOT = 0
                   AND RM-DETAIL-FIELD = FIELD-SAVE
                   AND RM-DETAIL-REASON = REASON-SAVE
               MOVE "Y" TO CK-OK
           END-IF
           MOVE "invalid nominal input keeps the plain reason"
               TO CK-WHAT
           PERFORM CHECK.

       SEAMS.
      *> Corner at mass_flux = 500, gamma = 5: a warning and a finite result.
           MOVE "chisholm_b_coefficient" TO RM-U-NAME
           MOVE 2 TO RM-U-N
           PERFORM FRESH
           MOVE 1 TO PUT-K
           MOVE 5.0 TO PUT-V
           MOVE 0 TO PUT-S
           PERFORM PUT-INPUT
           MOVE 2 TO PUT-K
           MOVE 500.0 TO PUT-V
           MOVE 10.0 TO PUT-S
           PERFORM PUT-INPUT
           PERFORM RM-U-CALL
           PERFORM RM-U-NOTE-SPLIT
           MOVE "N" TO CK-OK
           IF RM-STATUS = 0 AND RM-U-NOTE-KIND = 1
                   AND RM-U-OUT-STD-DEV > 0
                   AND RM-U-OUT-STD-DEV < 1.0E+300
               MOVE "Y" TO CK-OK
           END-IF
           MOVE "corner warns with a finite std_dev" TO CK-WHAT
           PERFORM CHECK
      *> u = 0 on the seam: no warning, zero deviation.
           PERFORM FRESH
           MOVE 2 TO PUT-K
           MOVE 500.0 TO PUT-V
           MOVE 0 TO PUT-S
           PERFORM PUT-INPUT
           PERFORM RM-U-CALL
           MOVE "N" TO CK-OK
           IF RM-STATUS = 0 AND RM-U-OUT-NOTE = 0
                   AND RM-U-OUT-STD-DEV = 0
               MOVE "Y" TO CK-OK
           END-IF
           MOVE "u = 0 at a seam" TO CK-WHAT
           PERFORM CHECK
      *> Away from the seam: no warning.
           PERFORM FRESH
           MOVE 700.0 TO PUT-V
           MOVE 1.0 TO PUT-S
           PERFORM PUT-INPUT
           PERFORM RM-U-CALL
           MOVE "N" TO CK-OK
           IF RM-STATUS = 0 AND RM-U-OUT-NOTE = 0
               MOVE "Y" TO CK-OK
           END-IF
           MOVE "away from a seam" TO CK-WHAT
           PERFORM CHECK
      *> Jump at gamma = 9.5: the only output is unavailable.
           PERFORM FRESH
           MOVE 1 TO PUT-K
           MOVE 9.5 TO PUT-V
           MOVE 0.1 TO PUT-S
           PERFORM PUT-INPUT
           MOVE 2 TO PUT-K
           MOVE 300.0 TO PUT-V
           MOVE 0 TO PUT-S
           PERFORM PUT-INPUT
           PERFORM RM-U-CALL
           MOVE "N" TO CK-OK
           IF RM-STATUS = RM-U-UNAVAILABLE
                   AND RM-U-OUT-VALUE = UNTOUCHED
                   AND RM-U-OUT-NOTE = -1
               MOVE "Y" TO CK-OK
           END-IF
           MOVE "jump: unavailable, nothing written" TO CK-WHAT
           PERFORM CHECK
      *> Correlated corner: a defined status.
           PERFORM FRESH
           MOVE 1 TO PUT-K
           MOVE 5.0 TO PUT-V
           MOVE 0.05 TO PUT-S
           PERFORM PUT-INPUT
           MOVE 2 TO PUT-K
           MOVE 500.0 TO PUT-V
           MOVE 10.0 TO PUT-S
           PERFORM PUT-INPUT
           MOVE 1.0 TO RM-U-CORR (1)
           MOVE 0.5 TO RM-U-CORR (2)
           MOVE 0.5 TO RM-U-CORR (3)
           MOVE 1.0 TO RM-U-CORR (4)
           MOVE 1 TO RM-U-USE-CORR
           PERFORM RM-U-CALL
           MOVE "N" TO CK-OK
           IF RM-STATUS = 0 OR RM-STATUS = RM-U-UNAVAILABLE
               MOVE "Y" TO CK-OK
           END-IF
           MOVE "correlated corner has a defined status" TO CK-WHAT
           PERFORM CHECK.

       UNAVAILABLE-OUTPUTS.
      *> friedel_multiplier at x = 0 has no slope: unavailable.
           MOVE "friedel_multiplier" TO RM-U-NAME
           MOVE 11 TO RM-U-N
           PERFORM FRESH
           MOVE 0 TO RM-U-VALUE (1)
           MOVE 0.001 TO RM-U-STD-DEV (1)
           MOVE 1000.0 TO RM-U-VALUE (2)
           MOVE 1.0 TO RM-U-VALUE (3)
           MOVE 0.001 TO RM-U-VALUE (4)
           MOVE 0.000018 TO RM-U-VALUE (5)
           MOVE 0.07 TO RM-U-VALUE (6)
           MOVE 300.0 TO RM-U-VALUE (7)
           MOVE 0.05 TO RM-U-VALUE (8)
           MOVE 0.02 TO RM-U-VALUE (9)
           MOVE 0.02 TO RM-U-VALUE (10)
           MOVE 9.81 TO RM-U-VALUE (11)
           PERFORM VARYING K FROM 2 BY 1 UNTIL K > 11
               MOVE 0 TO RM-U-STD-DEV (K)
           END-PERFORM
           PERFORM RM-U-CALL
           MOVE "N" TO CK-OK
           IF RM-STATUS = RM-U-UNAVAILABLE
                   AND RM-U-OUT-VALUE = UNTOUCHED
               MOVE "Y" TO CK-OK
           END-IF
           MOVE "x = 0 with std_dev: unavailable" TO CK-WHAT
           PERFORM CHECK
           PERFORM FRESH
           MOVE 0 TO RM-U-STD-DEV (1)
           PERFORM RM-U-CALL
           MOVE "N" TO CK-OK
           IF RM-STATUS = RM-U-UNAVAILABLE
               MOVE "Y" TO CK-OK
           END-IF
           MOVE "x = 0 exact: unavailable" TO CK-WHAT
           PERFORM CHECK.

      *> The three functions that the reference table does not list.
       CHAIN-B-FUNCTIONS.
           MOVE "chisholm_b_multiplier" TO RM-U-NAME
           PERFORM CHAIN-B-FOUR
           MOVE "chisholm_b_multiplier: status" TO CK-WHAT
           PERFORM CHECK
           MOVE "chisholm_b_gradient" TO RM-U-NAME
           PERFORM CHAIN-B-FOUR
           MOVE "chisholm_b_gradient: status" TO CK-WHAT
           PERFORM CHECK.

       CHAIN-B-FOUR.
           MOVE 4 TO RM-U-N
           PERFORM FRESH
           MOVE 0.3 TO RM-U-VALUE (1)
           MOVE 1000.0 TO RM-U-VALUE (2)
           MOVE 2000.0 TO RM-U-VALUE (3)
           MOVE 300.0 TO RM-U-VALUE (4)
           PERFORM VARYING K FROM 1 BY 1 UNTIL K > 4
               COMPUTE RM-U-STD-DEV (K) = 0.0001 * RM-U-VALUE (K)
           END-PERFORM
           PERFORM RM-U-CALL
           MOVE "N" TO CK-OK
           IF RM-STATUS = 0 OR RM-STATUS = RM-U-UNAVAILABLE
               MOVE "Y" TO CK-OK
           END-IF.

       COPY RMTWOPHP.
