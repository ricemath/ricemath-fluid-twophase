      *> Numbers with an uncertainty: the plain call, then the -U call of
      *> the same function. Plain calls do not change.
       IDENTIFICATION DIVISION.
       PROGRAM-ID. MEASURED-EXAMPLE.
       DATA DIVISION.
       WORKING-STORAGE SECTION.
       COPY RMTWOPH.
       COPY RMTWOPHU.
       01 RESULT-TEXT   PIC -9.9(6).
       01 PLAIN-OUT     COMP-2.
       01 PLAIN-X       COMP-2 VALUE 0.3.
       01 FOUR-PHASES.
          05 FOUR-FIELD COMP-2 OCCURS 4 TIMES.
       PROCEDURE DIVISION.
       MAIN-PARA.
           MOVE 1000.0 TO FOUR-FIELD (1)
           MOVE 1.2 TO FOUR-FIELD (2)
           MOVE 0.001 TO FOUR-FIELD (3)
           MOVE 0.000018 TO FOUR-FIELD (4)
           CALL STATIC "rm_fluidtwophase_zivi_void_fraction"
               USING BY VALUE PLAIN-X
                     BY REFERENCE FOUR-PHASES
                     BY REFERENCE PLAIN-OUT
                     BY VALUE 0
               RETURNING RM-STATUS
           END-CALL
           MOVE PLAIN-OUT TO RESULT-TEXT
           DISPLAY "plain " RM-STATUS " " RESULT-TEXT
      *> The -U call: x = 0.3 with a deviation of 0.01, phases exact.
           MOVE "zivi_void_fraction" TO RM-U-NAME
           MOVE 5 TO RM-U-N
           MOVE 0.3 TO RM-U-VALUE (1)
           MOVE 0.01 TO RM-U-STD-DEV (1)
           PERFORM VARYING RM-U-NOTE-KIND FROM 1 BY 1
                   UNTIL RM-U-NOTE-KIND > 4
               MOVE FOUR-FIELD (RM-U-NOTE-KIND)
                   TO RM-U-VALUE (RM-U-NOTE-KIND + 1)
               MOVE 0 TO RM-U-STD-DEV (RM-U-NOTE-KIND + 1)
           END-PERFORM
           PERFORM RM-U-CALL
           PERFORM RM-U-NOTE-TEXT
           MOVE RM-U-OUT-VALUE TO RESULT-TEXT
           DISPLAY "value " RM-STATUS " " RESULT-TEXT
           MOVE RM-U-OUT-STD-DEV TO RESULT-TEXT
           DISPLAY "std_dev " RESULT-TEXT
           MOVE RM-U-GRAD (1) TO RESULT-TEXT
           DISPLAY "gradient of x " RESULT-TEXT
           DISPLAY "note [" FUNCTION TRIM (RM-U-TEXT) "]"
      *> x = 1 with a deviation crosses a limit: near_limit, status 0.
           MOVE 1.0 TO RM-U-VALUE (1)
           PERFORM RM-U-CALL
           PERFORM RM-U-NOTE-SPLIT
           PERFORM RM-U-NOTE-TEXT
           DISPLAY "near limit " RM-STATUS " input " RM-U-NOTE-INPUT
               " " FUNCTION TRIM (RM-U-TEXT)
      *> x = 1.5 is invalid: the status and the field of the plain call.
           MOVE 1.5 TO RM-U-VALUE (1)
           PERFORM RM-U-CALL
           DISPLAY "invalid " RM-STATUS " "
               FUNCTION TRIM (RM-DETAIL-FIELD)
      *> A jump has no output: status 6 (unavailable).
           MOVE "chisholm_b_coefficient" TO RM-U-NAME
           MOVE 2 TO RM-U-N
           MOVE 9.5 TO RM-U-VALUE (1)
           MOVE 0.1 TO RM-U-STD-DEV (1)
           MOVE 300.0 TO RM-U-VALUE (2)
           MOVE 0 TO RM-U-STD-DEV (2)
           PERFORM RM-U-CALL
           DISPLAY "unavailable " RM-STATUS
      *> Exact inputs: the deviation is zero.
           MOVE "martinelli_parameter" TO RM-U-NAME
           MOVE 10.0 TO RM-U-VALUE (1)
           MOVE 0 TO RM-U-STD-DEV (1)
           MOVE 5.0 TO RM-U-VALUE (2)
           PERFORM RM-U-CALL
           MOVE RM-U-OUT-STD-DEV TO RESULT-TEXT
           DISPLAY "exact " RM-STATUS " " RESULT-TEXT
           STOP RUN.

       COPY RMTWOPHP.
