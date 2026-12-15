I will inspect the plan and the existing Ada units first.
I will complete the fixture reader, float helpers, and replay within ada/.
I will add focused tests before changes and use the current fixture tolerances.
I will run the Ada checks and the project gate, and record any limits here.
The merged row already has the reader and helpers. I found that replay state mixes functions and tests omit derivative fixtures and error rows; I will add regression coverage and correct these gaps.
The initial AUnit run failed on epsilon and nonfinite values. Added the Go helper cases for both precisions first; changed epsilon to Model_Epsilon and confined IEEE nonfinite arithmetic to the float helper unit.
Corrected the SPARK declaration placement after the compiler rejected a body-only aspect. Added error-kind replay checks and included the function name in monotonic keys so unrelated functions cannot share history.
