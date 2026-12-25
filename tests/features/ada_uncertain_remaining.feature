Feature: Remaining Ada uncertainty forms

  Scenario: No form is missing
    Given the C header in capi/include/ and the finished ada/
    When tools/check_ada_uncertain.py runs
    Then it exits 0 and prints no missing name

  Scenario: Remaining forms agree with the reference data
    Given the reference rows for each form that this task adds
    When the Ada tests run
    Then the value, the standard deviation and the gradient agree with the reference

  Scenario: The value has the bits of the plain result
    Given the same inputs
    When the plain call and the new uncertain form run
    Then the two values have the same bits

  Scenario: Correlated, seam and near-limit cases
    Given a correlated, a seam and a near-limit case
    When the new forms run
    Then the standard deviation and the note agree with the Rust core

  Scenario: An unavailable output stays unavailable
    Given an input for which the Rust core gives an unavailable output
    When the matching new form runs
    Then it gives the unavailable output and not a number
