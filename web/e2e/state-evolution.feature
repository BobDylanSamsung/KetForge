Feature: State evolution
  Beneath the circuit, a learner sees every amplitude before the first gate and after each one.

  Background:
    Given an empty 2-qubit circuit
    And I load the "Bell" example

  Scenario: Stepping through a circuit
    When I click the "Start" button
    Then the page shows "Step 0 of 2, before any gate"
    When I click the "Next" button
    Then the page shows "Step 1 of 2, after H on q0"

  Scenario: Jumping to a step
    When I move the step slider to 1
    Then the page shows "Step 1 of 2, after H on q0"

  Scenario: Playing the evolution
    When I click the "Start" button
    And I click the "Play" button
    Then the page shows "Step 2 of 2, after X on q1, controlled by q0"
    And the "Play" button is shown again

  Scenario: Drawing the amplitudes
    Then a disc is drawn for "11" at step 2
    But no disc is drawn for "01" at step 2

  Scenario: Reading an amplitude
    When I point at "11" at step 2
    Then the tooltip shows "|11⟩ after step 2"
    And the tooltip shows "50.0%"
