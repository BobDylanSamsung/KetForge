Feature: Circuit editor
  A learner builds a circuit by hand, with a mouse, a touch screen or only the keyboard.

  Background:
    Given an empty 2-qubit circuit

  Rule: A circuit can be built in more than one way

    Scenario: Building a Bell circuit by dragging
      When I drag "H" to the end of q0
      And I drag "CX" to the end of q1
      Then the circuit is:
        | H on q0                   |
        | X on q1, controlled by q0 |

    Scenario: Building a Bell circuit by clicking
      When I click "H" and then the end of q0
      And I click "CX" and then the end of q1
      Then the circuit is:
        | H on q0                   |
        | X on q1, controlled by q0 |

    Scenario: Building a Bell circuit with the keyboard
      When I press Enter on "H"
      And I press Enter on "CX"
      And I press "ArrowDown"
      Then the circuit is:
        | H on q0                   |
        | X on q1, controlled by q0 |

    Scenario: Loading an example
      Given I have placed "Z" on q0
      When I load the "GHZ" example
      Then the circuit is:
        | H on q0                   |
        | X on q1, controlled by q0 |
        | X on q2, controlled by q1 |

  Rule: A placed gate can be changed

    Scenario: Moving a gate
      Given I have placed "H" on q0
      And I have placed "X" on q0
      When I drag "H on q0" to the end of q1
      Then the circuit is:
        | X on q0 |
        | H on q1 |

    Scenario: Deleting a gate by dragging it off the circuit
      Given I have placed "H" on q0
      And I have placed "X" on q0
      When I drag "H on q0" off the circuit
      Then the circuit is:
        | X on q0 |

    Scenario: Adding a control to a gate
      Given I have placed "Z" on q0
      When I drag a control onto q1 of gate 1
      Then the circuit is:
        | Z on q0, controlled by q1 |

    Scenario: Changing an angle
      Given I have placed "Rx" on q0
      When I drag the angle slider to its lowest value and keep holding it
      Then the circuit is:
        | Rx(-2π) on q0 |
      When I release the slider
      And I undo once
      Then the circuit is:
        | Rx(π/2) on q0 |
