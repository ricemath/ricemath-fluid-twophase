Feature: Ada uncertainty coverage in the gate and on the user page

  Scenario: Coverage is complete
    Given the C header in capi/include/ and ada/
    When the check runs
    Then each function with an uncertainty form in the header has one in ada/ or is in the list of exceptions with a reason

  Scenario: A removed form makes the check fail
    Given a temporary copy of ada/ with one uncertainty form removed
    When the check runs on the copy
    Then it exits 1 and prints the name of the removed form

  Scenario: The gate runs the check
    Given tools/gate.sh
    When its steps are examined
    Then it calls tools/check_ada_uncertain.py and a non-zero exit of the check makes the gate fail

  Scenario: The user page shows the forms
    Given docs/ada.md
    When the test reads it
    Then it names each Ada function that has an uncertainty form and holds one example of a plain call and one example with an uncertainty

  Scenario: The generated pages are current
    Given the finished docs
    When the generators run again
    Then no file in docs/pages/ changes
