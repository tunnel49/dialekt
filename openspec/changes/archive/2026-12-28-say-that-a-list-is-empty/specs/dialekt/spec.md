## MODIFIED Requirements

### Requirement: A domain brings a vocabulary
A domain SHALL bring a vocabulary with a name, a version and three lists: kinds, actions and checks. A kind has
properties, each of a type of YAML's or another kind. An action or a check is a pattern with one function behind it. In
a pattern, `<lamp>` points at a thing, `<new lamp>` introduces one, and `[is | isn't]` holds a wording and its
opposite. An action can end in what it gives: `-> <str>`. Every kind can be introduced. A kind that is brought
twice, or used and not brought, is refused.

#### Scenario: The vocabularies that the examples use
- **WHEN** the vocabulary "lamps v0" is read -> $l
- **THEN** $l equals:
  ````
  |
    Kinds
      lamp: watts <number>, label <str>, timer <seq>
    Actions
      <lamp> is switched on
      <lamp> gets lost
      the label of <lamp> is read -> <str>
    Checks
      <lamp> [is | isn't] lit
  ````
- **WHEN** the vocabulary "rooms v0" is read -> $r
- **THEN** $r equals:
  ````
  |
    Kinds
      room: label <str>
    Actions
      <room> gets <new lamp>
    Checks
      <room> [has | doesn't have] <new lamp>
  ````
- **WHEN** the vocabulary "stage v0" is read -> $s
- **THEN** $s equals:
  ````
  |
    Kinds
      lamp: colour <str>, spot <map>
      rig: front <lamp>
    Actions
      <lamp> is switched on
    Checks
      <lamp> [is | isn't] lit
  ````
- **WHEN** the vocabulary "data v0" is read -> $d
- **THEN** $d equals:
  ````
  |
    Checks
      <value> [equals | doesn't equal] <value>
      <value> [equals | doesn't equal]: <value>
      <seq> [is | isn't] empty
  ````

#### Scenario: The vocabulary that these scenarios are written in
- **WHEN** the vocabulary "dialekt v0" is read -> $v
- **THEN** $v equals:
  ````
  |
    Kinds
      vocabulary: name <str>, version <str>, text <str>
      specification: text <str>, scenarios <str>, openspec_text <str>, mistakes <seq>, results <seq>, shown_values <seq>, lines <seq>
    Actions
      the vocabulary <str> is read -> <str>
      <specification> is read
      <specification> is run
    Checks
      <vocabulary> [is | isn't] sound
      <specification> [is | isn't] refused
      <specification> [passes | doesn't pass]
      <specification> runs <int> steps
  ````

### Requirement: A step has exactly one meaning
A vocabulary in which one clause can be read in two ways SHALL be refused before anything runs, wherever the two
readings come from: an action, a check, or the introduction of a thing. A name in a clause can stand for a thing of any
kind. A step that fits no pattern is a mistake that names the word where it went wrong. Neither the keyword nor the
steps around it change what a step means, but a step under Then that isn't a check is refused.

#### Scenario: One clause, two patterns
- **GIVEN** a vocabulary -> $V:
  ````
  text: |
    Kinds
      lamp: watts <int>
      room:
    Actions
      <room> gets <new lamp>
      <room> gets a lamp
  ````
- **AND** a vocabulary -> $W:
  ````
  text: |
    Kinds
      lamp:
      room:
    Checks
      <lamp> is ready
      <room> is ready
  ````
- **AND** a vocabulary -> $X:
  ````
  text: |
    Checks
      <str> equals <str>
      <int> equals <int>
  ````
- **AND** a vocabulary -> $Y:
  ````
  text: |
    Checks
      <value> equals <value>
  ````
- **THEN** $V isn't sound
- **AND** $W isn't sound
- **AND** $X isn't sound
- **AND** $Y is sound

#### Scenario: Words that don't fit
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Scenario: a misspelled word
      Given a lamp -> $A
      Then $A isn't litt

    Scenario: a string or a word for a name, and a name for a string
      Given a lamp with {label: A} -> $A
      Then "A" is lit
      And A is lit
      And $A.label equals $A
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at                 | word | cause        |
  |--------------------|------|--------------|
  | $A isn't litt      | litt | unknown word |
  | '"A" is lit'       | lit  | unknown word |
  | A is lit           | A    | unknown word |
  | $A.label equals $A | $A   | wrong kind   |

#### Scenario: The keyword doesn't change what a step does
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Scenario: an action after Given
      Given a lamp -> $A
      And $A is switched on
      Then $A is lit

    Scenario: a check after Given
      Given a lamp -> $A
      And $A is lit
      Then $A isn't lit
  ````
- **WHEN** $S is run
- **THEN** $S.results equals:
  | scenario              | result   | at        |
  |-----------------------|----------|-----------|
  | an action after Given | passes   |           |
  | a check after Given   | isn't so | $A is lit |

#### Scenario: Something is done under Then
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Scenario: an action
      Given a lamp -> $A
      Then $A is switched on
      And $A is lit

    Scenario: an introduction after a check
      Given a lamp -> $A
      Then $A isn't lit
      And a lamp -> $B

    Scenario: an action after the next When
      Given a lamp -> $A
      Then $A isn't lit
      When $A is switched on
      Then $A is lit
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at                | word | cause      |
  |-------------------|------|------------|
  | $A is switched on |      | stray line |
  | a lamp -> $B      |      | stray line |

## ADDED Requirements

### Requirement: A list can be empty
`data v0` SHALL bring the check `<seq> [is | isn't] empty`. A list is empty when it has no element. A null, a text and a
map have no such answer.

#### Scenario: Lists with and without elements
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Background:
      Given a lamp with {timer: []} -> $A
      And a lamp with {timer: [{at: 18:00, days: [], note: null}]} -> $B

    Scenario: no element
      Then $A.timer is empty

    Scenario: no element, in the opposite wording
      Then $A.timer isn't empty

    Scenario: an element
      Then $B.timer isn't empty
      And $B.timer[0].days is empty

    Scenario: an element that is null
      Given a lamp with {timer: [null]} -> $C
      Then $C.timer is empty

    Scenario: a null
      Then $B.timer[0].note is empty

    Scenario: a text
      Then $B.timer[0].at isn't empty
  ````
- **WHEN** $S is run
- **THEN** $S.results equals:
  | scenario                            | result                                                                     | at                           |
  |-------------------------------------|----------------------------------------------------------------------------|------------------------------|
  | no element                          | passes                                                                     |                              |
  | no element, in the opposite wording | isn't so                                                                   | $A.timer isn't empty         |
  | an element                          | passes                                                                     |                              |
  | an element that is null             | isn't so                                                                   | $C.timer is empty            |
  | a null                              | "couldn't be answered: $B.timer[0].note is a null, and a seq belongs here" | "$B.timer[0].note is empty"  |
  | a text                              | "couldn't be answered: $B.timer[0].at is a str, and a seq belongs here"    | "$B.timer[0].at isn't empty" |

#### Scenario: What can't be empty
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Scenario: a thing and a text
      Given a lamp -> $A
      Then $A is empty
      And $A.label is empty
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at                | word     | cause      |
  |-------------------|----------|------------|
  | $A is empty       | $A       | wrong kind |
  | $A.label is empty | $A.label | wrong kind |

#### Scenario: A vocabulary with the same words
- **GIVEN** a vocabulary -> $V:
  ````
  name: boxes
  version: v0
  text: |
    Kinds
      box:
    Checks
      <box> [is | isn't] empty
  ````
- **AND** a specification -> $S:
  ````
  text: |
    Feature: boxes
      Uses:
        data v0
        boxes v0

      Scenario: a box
        Given a box -> $B
        Then $B is empty
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at      | word | cause |
  |---------|------|-------|
  | "Uses:" |      | clash |
