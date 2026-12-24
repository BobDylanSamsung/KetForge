Feature: Step panels
  Beside the evolution, a learner reads exact values for the current step, samples the circuit
  and takes it away as Python.

  Background:
    Given an empty 2-qubit circuit

  # The expected values are those of Circuit(2).h(0).cx(0, 1).run_steps() in Python.
  Scenario: Building a Bell circuit and stepping through it
    When I drag "H" to the end of q0
    And I drag "CX" to the end of q1
    And I click the "Start" button
    Then the state table shows:
      | State | Probability | Amplitude |
      | \|00⟩ | 100.0%      | 1         |
      | \|01⟩ | 0.0%        | 0         |
      | \|10⟩ | 0.0%        | 0         |
      | \|11⟩ | 0.0%        | 0         |
    When I click the "Next" button
    Then the state table shows:
      | State | Probability | Amplitude |
      | \|00⟩ | 50.0%       | 1/√2      |
      | \|01⟩ | 50.0%       | 1/√2      |
      | \|10⟩ | 0.0%        | 0         |
      | \|11⟩ | 0.0%        | 0         |
    When I click the "Next" button
    Then the state table shows:
      | State | Probability | Amplitude |
      | \|00⟩ | 50.0%       | 1/√2      |
      | \|01⟩ | 0.0%        | 0         |
      | \|10⟩ | 0.0%        | 0         |
      | \|11⟩ | 50.0%       | 1/√2      |

  Scenario: Reading what the current gate does
    Given I load the "Bell" example
    Then the "Operator" is "I ⊗ |0⟩⟨0| + X ⊗ |1⟩⟨1|"
    And the state "Before" is "1/√2|00⟩ + 1/√2|01⟩"
    And the state "After" is "1/√2|00⟩ + 1/√2|11⟩"

  Scenario: Seeing a qubit lose its own state as it becomes entangled
    Given I load the "Bell" example
    When I move the step slider to 1
    Then the Bloch vector of q0 is "x 1, y 0, z 0, length 1"
    And the Bloch vector of q1 is "x 0, y 0, z 1, length 1"
    When I move the step slider to 2
    Then the Bloch vector of q0 is "x 0, y 0, z 0, length 0"

  # The expected counts are those of state.sample(shots, seed=seed) in Python.
  Scenario: Sampling with a chosen number of shots and seed
    Given I load the "Bell" example
    When I set "Shots" to "1000"
    And I set "Seed" to "7"
    Then the counts are:
      | \|00⟩ | 519 |
      | \|11⟩ | 481 |
    When I set "Shots" to "100"
    And I set "Seed" to "3"
    Then the counts are:
      | \|00⟩ | 48 |
      | \|11⟩ | 52 |

  Scenario Outline: Refusing a <field> that cannot be used
    Given I load the "Bell" example
    When I set "Shots" to "100"
    And I set "Seed" to "3"
    And I set "<field>" to "<value>"
    Then the page shows "<message>"
    And the counts are:
      | \|00⟩ | 48 |
      | \|11⟩ | 52 |

    Examples:
      | field | value | message                                              |
      | Shots | 0     | Shots must be a whole number from 1 to 100,000.      |
      | Seed  | 1.5   | Seed must be a whole number from 0 to 2^53 − 1.      |

  Scenario: Copying the circuit as Python
    Given I load the "Bell" example
    When I set "Shots" to "100"
    And I set "Seed" to "3"
    And I click the "Copy" button
    Then the clipboard holds:
      """
      from ketforge import Circuit

      circuit = Circuit(2)
      circuit.h(0)
      circuit.cx(0, 1)

      print(circuit)
      state = circuit.run()
      counts = state.sample(100, seed=3)
      print(counts)
      """

  Scenario: Every view follows an angle while it is dragged
    Given I have placed "Rx" on q0
    When I drag the angle slider to its lowest value and keep holding it
    Then the state "After" is "-|00⟩"
    And the state table shows:
      | State | Probability | Amplitude |
      | \|00⟩ | 100.0%      | -1        |
      | \|01⟩ | 0.0%        | 0         |
      | \|10⟩ | 0.0%        | 0         |
      | \|11⟩ | 0.0%        | 0         |
    And the counts are:
      | \|00⟩ | 1000 |
    And the page shows "circuit.rx(0, -2 * pi)"
