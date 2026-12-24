Feature: First visit
  Someone who follows a link to the page sees a finished algorithm, not an empty circuit.

  Scenario: Opening the page
    Given I have just opened the page
    Then the page shows "Step 12 of 12, after H on q1"
    And the state table shows:
      | State | Probability | Amplitude |
      | \|00⟩ | 0.0%        | 0         |
      | \|01⟩ | 0.0%        | 0         |
      | \|10⟩ | 0.0%        | 0         |
      | \|11⟩ | 100.0%      | -1        |
