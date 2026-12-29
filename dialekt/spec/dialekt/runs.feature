Feature: runs
  Says what happens when a specification runs, and what a scenario that stops tells. What all these features share is in
  [README.md](README.md).

  Uses:
    /dialekt/dsl/data.yaml
    /dialekt/dsl/dialekt.yaml

  Rule: Every scenario runs on its own
    Every scenario SHALL run in a domain made for it, with no thing or name from another scenario. The steps of the
    background come first in each. A scenario stops at its first failure. How a domain gets its answers is its own
    matter: it can answer by itself, call code or ask another program. dialekt asks every domain the same things, and a
    specification never shows which it is.

    # From OpenSpec: dialekt / A scenario begins with the background, and nothing else
    @task_3
    Scenario: A scenario begins with the background, and nothing else
      Given a specification: -> $S
        ```
        scenarios: |
          Background:
            Given a room -> $R

          Scenario: a lamp in the room
            When $R gets a lamp
            Then $R has a lamp

          Scenario: another room
            Then $R doesn't have a lamp
        ```
      When $S is run
      Then $S passes
      And $S runs 5 steps

    # From OpenSpec: dialekt / It stops at the first failure
    @task_3
    Scenario: It stops at the first failure
      Given a specification: -> $S
        ```
        scenarios: |
          Scenario: fails early
            Given a lamp -> $A
            Then $A is lit
            And $A isn't lit
        ```
      When $S is run
      Then $S doesn't pass
      And $S runs 2 steps

  Rule: A check that isn't so fails its scenario
    A scenario SHALL fail at the first check that isn't so, and a check in its opposite wording fails when it is so. The
    failure shows the step, and the value of every name and every property in it.

    # From OpenSpec: dialekt / Both wordings, so and not so
    @task_3
    Scenario: Both wordings, so and not so
      Given a specification: -> $S
        ```
        scenarios: |
          Scenario: dark, and said to be lit
            Given a lamp -> $A
            Then $A is lit

          Scenario: lit, and said not to be
            Given a lamp -> $A
            When $A is switched on
            Then $A is lit
            And $A isn't lit
        ```
      When $S is run
      Then $S.results equals:
        | scenario                 | result   | at           |
        |--------------------------|----------|--------------|
        | dark, and said to be lit | isn't so | $A is lit    |
        | lit, and said not to be  | isn't so | $A isn't lit |

    # From OpenSpec: dialekt / A failure shows the values in its step
    @task_15
    Scenario: A failure shows the values in its step
      Given a specification: -> $S
        ```
        scenarios: |
          Scenario: a number
            Given a lamp with {watts: 40} -> $A
            Then $A.watts equals 60

          Scenario: a name and a property
            Given a lamp with {watts: 40, label: Desk} -> $A
            And a lamp with {label: Shelf} -> $B
            When the label of $A is read -> $t
            Then $B.label equals $t

          Scenario: a table
            Given a lamp with {timer: [{from: 18:00, watts: 40}]} -> $A
            Then $A.timer equals:
              | from  | watts |
              |-------|-------|
              | 18:00 | 60    |

          Scenario: a check without a value
            Given a lamp -> $A
            Then $A is lit
        ```
      When $S is run
      Then $S.shown_values equals:
        ```
        - $A.watts: 40
        - $B.label: Shelf
          $t: Desk
        - $A.timer:
            - {from: 18:00, watts: 40}
        - {}
        ```

  Rule: An error is never an answer
    A function that can't answer a check SHALL give an error, and the scenario then stops at that step, whichever
    wording it has. An action that can't be done stops it too. The failure says "couldn't be answered" or "couldn't be
    done", with the error's own text. Where the refusal is what a specification is about, the vocabulary has an action
    that tries: "we try to set $x to -1 -> $answer" is done, and "$answer is refused" checks it.

    # From OpenSpec: dialekt / What can't be answered or done
    @task_15
    Scenario: What can't be answered or done
      Given a specification: -> $S
        ```
        scenarios: |
          Background:
            Given a room -> $R
            When $R gets a lamp with {watts: 40} -> $A
            And $A gets lost

          Scenario: a check
            Then $A is lit

          Scenario: its opposite wording
            Then $A isn't lit

          Scenario: looking for a thing
            Then $R has a lamp with {watts: 40}

          Scenario: looking for it in the opposite wording
            Then $R doesn't have a lamp with {watts: 40}

          Scenario: a property
            Then $A.watts equals 40

          Scenario: a property that nobody gave
            Then $R.label doesn't equal "Study"

          Scenario: an action
            When $A is switched on
            Then $A is lit
        ```
      When $S is run
      Then $S.results equals:
        | scenario                               | result                                        | at                                        |
        |----------------------------------------|-----------------------------------------------|-------------------------------------------|
        | a check                                | "couldn't be answered: the lamp is lost"      | $A is lit                                 |
        | its opposite wording                   | "couldn't be answered: the lamp is lost"      | $A isn't lit                              |
        | looking for a thing                    | "couldn't be answered: the lamp is lost"      | '$R has a lamp with {watts: 40}'          |
        | looking for it in the opposite wording | "couldn't be answered: the lamp is lost"      | "$R doesn't have a lamp with {watts: 40}" |
        | a property                             | "couldn't be answered: the lamp is lost"      | $A.watts equals 40                        |
        | a property that nobody gave            | "couldn't be answered: the room has no label" | $R.label doesn't equal "Study"            |
        | an action                              | "couldn't be done: the lamp is lost"          | $A is switched on                         |

  Rule: An OpenSpec specification runs as it stands
    dialekt SHALL run the scenarios in an OpenSpec `spec.md` as it runs those of a feature. The list under `Uses:`
    stands in its Purpose, a requirement is a rule, a bullet that begins with a bold keyword is a step, and a code block
    or a table under it belongs to that step. Below the Purpose, a heading of another form and a step outside a scenario
    are refused. A mistake or a failure names its line in the `spec.md`.

    # From OpenSpec: dialekt / The scenarios of every requirement are run
    @task_3
    Scenario: The scenarios of every requirement are run
      Given a specification: -> $S
        """
        openspec_text: |
          # lamps Specification

          ## Purpose
          What a lamp does.

          Uses:
            data v0
            lamps v0

          ## Requirements

          ### Requirement: A lamp is lit once it is switched on
          A lamp SHALL be lit once it is switched on.

          #### Scenario: switched on
          - **GIVEN** a lamp -> $A
          - **WHEN** $A is switched on
          - **THEN** $A is lit

          ### Requirement: A lamp keeps its timer
          A lamp SHALL keep the timer that it was given.

          #### Scenario: a block and a table under their bullets
          - **GIVEN** a lamp: -> $A
            ```
            timer:
              - start: "18:00"
            ```
          - **THEN** $A.timer equals:
            | start |
            |-------|
            | 18:00 |
          - **AND** $A is lit
        """
      When $S is run
      Then $S.results equals:
        | scenario                                | result   | at        |
        |-----------------------------------------|----------|-----------|
        | switched on                             | passes   |           |
        | a block and a table under their bullets | isn't so | $A is lit |
      And $S.lines equals:
        ```
        [33]
        ```

    # From OpenSpec: dialekt / A heading or a step in the wrong form
    @task_3
    Scenario: A heading or a step in the wrong form
      Given a specification: -> $S
        ```
        openspec_text: |
          # lamps Specification

          Uses:
            lamps v0

          ## Requirements

          ### Requirement: A lamp is dark at first
          A lamp SHALL be dark at first.
          - **THEN** a step above the first scenario

          #### Scenario: right
          - **GIVEN** a lamp -> $A
          - **THEN** $A isn't lit

          ##### Scenario: one mark too many
          - **GIVEN** a lamp -> $A
          - **THEN** $A is lit

          #### scenario: a small letter
          - **GIVEN** a lamp -> $A
          - **THEN** $A is lit

          ### requirement: a small letter too
          A lamp SHALL be dark.
        ```
      When $S is read
      Then $S.mistakes equals:
        | at                                           | word | cause      |
        |----------------------------------------------|------|------------|
        | "- **THEN** a step above the first scenario" |      | stray line |
        | "##### Scenario: one mark too many"          |      | stray line |
        | "#### scenario: a small letter"              |      | stray line |
        | "### requirement: a small letter too"        |      | stray line |

  @task_55
  Rule: A tag doesn't change what a scenario means
    A specification with tags SHALL be read and run as it is without them. Tags are there to pick scenarios by.

    @task_55
    Scenario: Tags on a feature, a rule and a scenario
      Given a specification: -> $S
        ```
        text: |
          @home
          Feature: lamps
            Uses:
              lamps v0

            @new
            Rule: A lamp is lit once it has been switched on

              @task_7 @slow
              Scenario: switched on
                Given a lamp -> $A
                When $A is switched on
                Then $A is lit

              Scenario: said to be lit
                Given a lamp -> $A
                Then $A is lit
        ```
      When $S is run
      Then $S.results equals:
        | scenario       | result   | at        |
        |----------------|----------|-----------|
        | switched on    | passes   |           |
        | said to be lit | isn't so | $A is lit |
