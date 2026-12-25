Feature: First half of the missing Ada uncertainty forms

  Scenario: The first half is written
    Given the list of missing names from before the first new form
    When the check runs on the finished work
    Then no name from the first half of that list in byte order is printed as missing

  Scenario: New forms agree with the reference data
    Given the reference rows for each new form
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
