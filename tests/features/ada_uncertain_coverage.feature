Feature: Ada uncertainty coverage check

  Scenario: A missing form is reported
    Given a temporary C header with one uncertainty form that a temporary copy of ada/ does not have
    When tools/check_ada_uncertain.py runs on them
    Then it exits 1 and prints the name of that function

  Scenario: The f32 form counts with its f64 form
    Given a header that has an f64 form and an _f32 form of the same function
    When the check makes its list
    Then the function is counted one time

  Scenario: An exception needs a real reason
    Given an entry in the list of exceptions with an empty reason or the reason 'Not written yet'
    When the check runs
    Then it exits 1 and prints the name of that entry
