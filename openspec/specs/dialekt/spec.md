# dialekt Specification

## Purpose

Says how dialekt, the language for specifications that run, reads a specification, what a step in it means, and when a
scenario passes. Its scenarios are written in dialekt, and dialekt runs them.

The specifications inside the scenarios are about lamps, only because something has to be specified there. A lamp is
lit once it has been switched on, and a room has the lamps that it got. A lamp that got lost can't be read or switched
on. Where only the scenarios of such a specification are written out, it uses `data v0`, `lamps v0` and `rooms v0`.

A specification that is read has mistakes. Each says at which step or line it is, the word where it went wrong if there
is one, and one of ten causes:

- unknown word: no pattern fits. The word is the first one after which none could fit any more.
- unknown name: nobody gave that name, or it is given to what a step says isn't there. If a step with a mistake may have
  given it, only that step is told.
- wrong kind: the clause exists, but not for a thing of this kind or a value of this type. The word is the name or the
  value.
- taken name: the scenario has given the name already, or the vocabulary is already on the list.
- missing check: the scenario checks nothing.
- stray line: a line or a step that isn't what belongs in its place, or a form that dialekt doesn't have yet.
- unreadable block: a block or a table that can't be read, or that doesn't go with the end of its step. The step is told.
- unknown vocabulary: there is none with that name, or not in that version, or a step begins with a name that the list
  doesn't give. The word is the name or the version.
- unknown kind: a vocabulary on the list uses a kind that none of those it can use brings. The word is the kind.
- clash: the vocabularies on the list can't be used together.

A specification that is run has results, one for each scenario: "passes", "isn't so" for a check that failed, or what
kept a step from being answered or done, and at which step.

Uses:
  data v0
  dialekt v0

## Requirements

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

### Requirement: A specification names its vocabularies
A specification SHALL list the vocabularies that its sentences come from, under a line `Uses:` above its first
scenario: on each line a name and a version. The list stands once and ends at a blank line. Two vocabularies on the
list clash when they bring the same kind or could claim the same sentence, whether the specification uses it or not. A
vocabulary can use a kind that another one on the list brings. A mistake in the list is told before any step is read.

#### Scenario: Two vocabularies in one specification
- **GIVEN** a specification -> $S:
  ````
  text: |
    Feature: lamps
      Uses:
        lamps v0
        rooms v0

      This line isn't on the list any more.

      Scenario: a lamp for a room
        Given a room -> $R
        When $R gets a lamp -> $A
        And $A is switched on
        Then $A is lit
        And $R has a lamp
  ````
- **WHEN** $S is run
- **THEN** $S passes

#### Scenario: A sentence from a vocabulary that isn't listed
- **GIVEN** a specification -> $S:
  ````
  text: |
    Feature: lamps
      Uses:
        lamps v0

      Scenario: a room
        Given a lamp -> $A
        And a room -> $R
        Then $A isn't lit
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at           | word | cause        |
  |--------------|------|--------------|
  | a room -> $R | room | unknown word |

#### Scenario: Lines that don't belong on the list
- **GIVEN** a specification -> $S:
  ````
  text: |
    Feature: lamps
      Uses:
        candles v0
        lamps v9
        rooms v0
        rooms v0
        lamps
        - data v0
        data v0 as lamps

      Uses:
        data v0

      Scenario: a lamp
        Given a lamp -> $A
        Then $A isn't lit
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at               | word    | cause              |
  |------------------|---------|--------------------|
  | candles v0       | candles | unknown vocabulary |
  | lamps v9         | v9      | unknown vocabulary |
  | rooms v0         | rooms   | taken name         |
  | lamps            |         | stray line         |
  | "- data v0"      |         | stray line         |
  | data v0 as lamps | lamps   | taken name         |
  | "Uses:"          |         | stray line         |
- **AND** $S.lines equals:
  ```
  [3, 4, 6, 7, 8, 9, 11]
  ```

#### Scenario: Two vocabularies with the same sentence
- **GIVEN** a vocabulary -> $V:
  ````
  name: torches
  version: v0
  text: |
    Kinds
      torch:
    Actions
      <torch> is switched on
  ````
- **AND** a specification -> $S:
  ````
  text: |
    Feature: lamps
      Uses:
        lamps v0
        torches v0

      Scenario: a lamp
        Given a lamp -> $A
        Then $A isn't lit
  ````
- **AND** a specification -> $T:
  ````
  scenarios: |
    Scenario: a lamp
      Given a lamp -> $A
      Then $A isn't lit
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at      | word | cause |
  |---------|------|-------|
  | "Uses:" |      | clash |
- **WHEN** $T is read
- **THEN** $T isn't refused

#### Scenario: A kind from a vocabulary that isn't listed
- **GIVEN** a specification -> $S:
  ````
  text: |
    Feature: lamps
      Uses:
        rooms v0

      Scenario: an empty room
        Given a room -> $R
        Then $R doesn't have a lamp
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at      | word | cause        |
  |---------|------|--------------|
  | "Uses:" | lamp | unknown kind |

### Requirement: A vocabulary can be listed under a name
Two vocabularies that clash SHALL work together when one is listed under a name, as in `stage v0 as theatre`. Each of
its sentences then says so, as in `on theatre: $A is lit`, for its own step only. A thing keeps the kind that it was
introduced with, and a lamp of the theatre is no other lamp. A vocabulary under a name can use the kinds of those
without one, but not the other way around. A property can be read in any step. No pattern begins like `on theatre:`.

#### Scenario: Two kinds of lamp in one specification
- **GIVEN** a specification -> $S:
  ````
  text: |
    Feature: lamps
      Uses:
        data v0
        lamps v0
        rooms v0 as house
        stage v0 as theatre

      Scenario: a lamp at home and one in the theatre
        Given on house: a room -> $R
        And on theatre: a lamp with {colour: red} -> $B
        When on house: $R gets a lamp -> $A
        And on theatre: $B is switched on
        Then on theatre: $B is lit
        And $A isn't lit
        And $B.colour equals "red"
  ````
- **WHEN** $S is run
- **THEN** $S passes

#### Scenario: Sentences in the wrong vocabulary
- **GIVEN** a specification -> $S:
  ````
  text: |
    Feature: lamps
      Uses:
        lamps v0
        stage v0 as theatre

      Scenario: a lamp at home and one in the theatre
        Given a lamp -> $A
        And on theatre: a lamp -> $B
        And on theatre: a lamp with {watts: 40} -> $C
        When $B is switched on
        And on theatre: $A is switched on
        And on theatre: $B gets lost
        And on stage: $B is switched on
        Then $A isn't lit
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at                                          | word  | cause              |
  |---------------------------------------------|-------|--------------------|
  | 'on theatre: a lamp with {watts: 40} -> $C' | watts | unknown word       |
  | $B is switched on                           | $B    | wrong kind         |
  | "on theatre: $A is switched on"             | $A    | wrong kind         |
  | "on theatre: $B gets lost"                  | gets  | unknown word       |
  | "on stage: $B is switched on"               | stage | unknown vocabulary |

#### Scenario: A kind that only a named vocabulary brings
- **GIVEN** a specification -> $S:
  ````
  text: |
    Feature: lamps
      Uses:
        lamps v0 as light
        rooms v0

      Scenario: an empty room
        Given a room -> $R
        Then $R doesn't have a lamp
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at      | word | cause        |
  |---------|------|--------------|
  | "Uses:" | lamp | unknown kind |

### Requirement: A step points at a thing by its name
A step that introduces or finds a thing SHALL be able to end in an arrow and a name for it, as in `a lamp -> $A`. A name
is `$` and letters or digits. The article is "an" before a vowel. Later steps point at the thing by its name alone, and
in no other way. A name is given once in a scenario, whatever the kind. A name that nobody gave, or a thing of a kind
that doesn't fit there, is refused before anything runs.

#### Scenario: Two things of one kind
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Scenario: two lamps
      Given a lamp -> $A
      And a lamp -> $B
      When $A is switched on
      Then $A is lit
      And $B isn't lit

    Scenario: a name like a word of the vocabulary
      Given a lamp -> $lit
      Then $lit isn't lit
  ````
- **WHEN** $S is run
- **THEN** $S passes

#### Scenario: Names that are refused
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Scenario: nobody gave it
      Given a lamp -> $A
      Then $B isn't lit

    Scenario: only another scenario gave it
      Given a lamp -> $C
      Then $A isn't lit

    Scenario: a room isn't lit
      Given a room -> $R
      Then $R isn't lit

    Scenario: given twice
      Given a lamp -> $A
      And a room -> $A
      Then $A isn't lit

    Scenario: given to what isn't there
      Given a room -> $R
      Then $R doesn't have a lamp -> $C

    Scenario: no name at all
      Given a lamp -> $A
      Then the lamp isn't lit
      And it isn't lit
      And the lamp $A isn't lit
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at                           | word | cause        |
  |------------------------------|------|--------------|
  | $B isn't lit                 | $B   | unknown name |
  | $A isn't lit                 | $A   | unknown name |
  | $R isn't lit                 | $R   | wrong kind   |
  | a room -> $A                 | $A   | taken name   |
  | $R doesn't have a lamp -> $C | $C   | unknown name |
  | the lamp isn't lit           | lamp | unknown word |
  | it isn't lit                 | it   | unknown word |
  | the lamp $A isn't lit        | lamp | unknown word |

#### Scenario: The ways to introduce a thing
- **GIVEN** a vocabulary -> $V:
  ````
  name: offices
  version: v0
  text: |
    Kinds
      office: floor <int>, label <str>
    Checks
      <office> [is | isn't] open
  ````
- **AND** a specification -> $S:
  ````
  text: |
    Feature: offices
      Uses:
        offices v0

      Scenario: with and without a name and properties
        Given an office
        And an office -> $A
        And an office with {floor: 3}
        And an office with {floor: 3, label: North} -> $North2
        Then $North2 is open

      Scenario: the wrong article
        Given a office -> $C
        Then $C is open
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at             | word | cause        |
  |----------------|------|--------------|
  | a office -> $C | a    | unknown word |

### Requirement: A check that isn't so fails its scenario
A scenario SHALL fail at the first check that isn't so, and a check in its opposite wording fails when it is so. The
failure shows the step, and the value of every name and every property in it.

#### Scenario: Both wordings, so and not so
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Scenario: dark, and said to be lit
      Given a lamp -> $A
      Then $A is lit

    Scenario: lit, and said not to be
      Given a lamp -> $A
      When $A is switched on
      Then $A is lit
      And $A isn't lit
  ````
- **WHEN** $S is run
- **THEN** $S.results equals:
  | scenario                 | result   | at           |
  |--------------------------|----------|--------------|
  | dark, and said to be lit | isn't so | $A is lit    |
  | lit, and said not to be  | isn't so | $A isn't lit |

#### Scenario: A failure shows the values in its step
- **GIVEN** a specification -> $S:
  ````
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
  ````
- **WHEN** $S is run
- **THEN** $S.shown_values equals:
  ```
  - $A.watts: 40
  - $B.label: Shelf
    $t: Desk
  - $A.timer:
      - {from: 18:00, watts: 40}
  - {}
  ```

### Requirement: An error is never an answer
A function that can't answer a check SHALL give an error, and the scenario then stops at that step, whichever wording
it has. An action that can't be done stops it too. The failure says "couldn't be answered" or "couldn't be done", with
the error's own text. Where the refusal is what a specification is about, the vocabulary has an action that tries: "we
try to set $x to -1 -> $answer" is done, and "$answer is refused" checks it.

#### Scenario: What can't be answered or done
- **GIVEN** a specification -> $S:
  ````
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
  ````
- **WHEN** $S is run
- **THEN** $S.results equals:
  | scenario                               | result                                        | at                                        |
  |----------------------------------------|-----------------------------------------------|-------------------------------------------|
  | a check                                | "couldn't be answered: the lamp is lost"      | $A is lit                                 |
  | its opposite wording                   | "couldn't be answered: the lamp is lost"      | $A isn't lit                              |
  | looking for a thing                    | "couldn't be answered: the lamp is lost"      | '$R has a lamp with {watts: 40}'          |
  | looking for it in the opposite wording | "couldn't be answered: the lamp is lost"      | "$R doesn't have a lamp with {watts: 40}" |
  | a property                             | "couldn't be answered: the lamp is lost"      | $A.watts equals 40                        |
  | a property that nobody gave            | "couldn't be answered: the room has no label" | $R.label doesn't equal "Study"            |
  | an action                              | "couldn't be done: the lamp is lost"          | $A is switched on                         |

### Requirement: A value is written out, or held by a name or a thing
Where a pattern has a type, such as `<str>`, a step SHALL be able to give a value of it in three ways: written out, as
a name that holds one, as in "$t", or as a property of a thing, as in "$A.label". It is the same clause with the
same function, which gets the value and can't tell which way it was written.

#### Scenario: The three ways to give a value
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Background:
      Given a lamp with {label: "Desk: left"} -> $A
      And a room with {label: Study} -> $R
      When the label of $A is read -> $t

    Scenario: written out
      Then $A.label equals "Desk: left"
      And $R.label equals "Study"

    Scenario: held by a name
      Given a lamp with {label: $t} -> $B
      Then $A.label equals $t
      And $B.label equals "Desk: left"

    Scenario: held by a thing
      Given a lamp with {label: Study} -> $B
      Then $B.label equals $R.label

    Scenario: another value
      Then $R.label equals $t
  ````
- **WHEN** $S is run
- **THEN** $S.results equals:
  | scenario        | result   | at                 |
  |-----------------|----------|--------------------|
  | written out     | passes   |                    |
  | held by a name  | passes   |                    |
  | held by a thing | passes   |                    |
  | another value   | isn't so | $R.label equals $t |

### Requirement: A pattern says which types it takes
A pattern SHALL take only values of the types that it names, and nothing is converted to fit. `<value>` takes any type,
but every `<value>` of one pattern takes the same one. `<number>` takes an int or a float, and those two are one type
to `<value>`. A type that doesn't fit is refused before anything runs. dialekt itself compares nothing: "equals" comes
from the data vocabulary, which gives an error when two types meet inside a seq or a map.

#### Scenario: Types that don't fit
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Background:
      Given a lamp with {watts: 40, label: "40"} -> $A
      When the label of $A is read -> $t

    Scenario: a text for a number
      Given a lamp with {watts: "40"} -> $B
      And a lamp with {watts: $t} -> $C
      Then $A isn't lit

    Scenario: a number, a bool and a list for a text
      Given a lamp with {label: 40} -> $B
      And a lamp with {label: true} -> $C
      And a lamp -> $D:
        ```
        label:
          - Desk
        ```
      Then $A isn't lit

    Scenario: a text for a lamp
      Then $t isn't lit

    Scenario: two types in one check
      Then $A.watts equals "40"
      And $A.watts doesn't equal "40"
      And $A.watts equals $A.label
      And $A.label equals:
        ```
        - Desk
        ```
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at                                | word   | cause      |
  |-----------------------------------|--------|------------|
  | 'a lamp with {watts: "40"} -> $B' | "40"   | wrong kind |
  | 'a lamp with {watts: $t} -> $C'   | $t     | wrong kind |
  | 'a lamp with {label: 40} -> $B'   | "40"   | wrong kind |
  | 'a lamp with {label: true} -> $C' | "true" | wrong kind |
  | "a lamp -> $D:"                   |        | wrong kind |
  | $t isn't lit                      | $t     | wrong kind |
  | $A.watts equals "40"              | "40"   | wrong kind |
  | $A.watts doesn't equal "40"       | "40"   | wrong kind |
  | $A.watts equals $A.label          | $A.label | wrong kind |
  | "$A.label equals:"                |        | wrong kind |

#### Scenario: Whole numbers and decimals
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Scenario: two lamps
      Given a lamp with {watts: 40} -> $A
      And a lamp with {watts: 40.5} -> $B
      Then $A.watts equals 40.0
      And $A.watts doesn't equal $B.watts
  ````
- **WHEN** $S is run
- **THEN** $S passes

### Requirement: A value is YAML, wherever it stands
A value has one of YAML's types: `<str>`, `<int>`, `<float>`, `<bool>`, `<seq>` or `<map>`. It SHALL mean the same on
the step's line, in a table cell and in a block. On the line a str stands in quotes, and a seq or a map stands only in a
new thing's properties. A block is one YAML document and the last value of its step. That step ends in `:`, and so does
its pattern, as in `equals: <map>`. What JSON can't hold, such as `.nan`, is refused.

#### Scenario: The same value in other forms
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Scenario: a number in a block
      Given a lamp -> $A:
        ```
        watts:
          40
        ```
      Then $A.watts equals 40

    Scenario: a text in a block
      Given a lamp with {label: by the window} -> $A
      Then $A.label equals:
        ```
        by the window
        ```

    Scenario: a list on one line, with its keys in another order
      Given a lamp -> $A:
        ```
        timer:
          - start: "18:00"
            end: "23:00"
        ```
      Then $A.timer equals:
        ```
        [{end: "23:00", start: "18:00"}]
        ```
  ````
- **WHEN** $S is run
- **THEN** $S passes

#### Scenario: Another value
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Background:
      Given a lamp -> $A:
        ```
        label: |
          Desk
            "by the window"
        ```
      And a lamp -> $B:
        ```
        timer:
          - start: "18:00"
            watts: 40
        ```

    Scenario: the same text
      Then $A.label equals:
        ```
        |
          Desk
            "by the window"
        ```

    Scenario: other spaces
      Then $A.label equals:
        ```
        |
          Desk
          "by the window"
        ```

    Scenario: another number
      Then $B.timer equals:
        ```
        - {start: "18:00", watts: 60}
        ```

    Scenario: another key
      Then $B.timer equals:
        ```
        - {begin: "18:00", watts: 40}
        ```

    Scenario: one more
      Then $B.timer equals:
        ```
        - {start: "18:00", watts: 40}
        - {start: "23:00", watts: 0}
        ```

    Scenario: a text where the number was
      Then $B.timer equals:
        ```
        - {start: "18:00", watts: "40"}
        ```
  ````
- **WHEN** $S is run
- **THEN** $S.results equals:
  | scenario                    | result                                                      | at                 |
  |-----------------------------|-------------------------------------------------------------|--------------------|
  | the same text               | passes                                                      |                    |
  | other spaces                | isn't so                                                    | "$A.label equals:" |
  | another number              | isn't so                                                    | "$B.timer equals:" |
  | another key                 | isn't so                                                    | "$B.timer equals:" |
  | one more                    | isn't so                                                    | "$B.timer equals:" |
  | a text where the number was | "couldn't be answered: an int can't be compared with a str" | "$B.timer equals:" |

#### Scenario: Blocks that can't be read
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Scenario: a YAML mistake, and two documents
      Given a lamp -> $A
      Then $A.label equals:
        ```
        Desk: by: the window
        ```
      And $A.timer equals:
        ```
        start: "18:00"
        ---
        end: "23:00"
        ```

    Scenario: a number that is none, and a key that isn't a text
      Given a lamp -> $A:
        ```
        timer:
          - .nan
        ```
      And a lamp -> $B:
        ```
        timer:
          - 18: 40
        ```
      Then $A isn't lit

    Scenario: a block or a table without a colon, and a colon without either
      Given a lamp -> $A
        ```
        label: Desk
        ```
      And a lamp -> $B
        | start |
        |-------|
      Then $C.label equals:
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at                 | word | cause            |
  |--------------------|------|------------------|
  | "$A.label equals:" |      | unreadable block |
  | "$A.timer equals:" |      | unreadable block |
  | "a lamp -> $A:"    |      | unreadable block |
  | "a lamp -> $B:"    |      | unreadable block |
  | a lamp -> $A       |      | unreadable block |
  | a lamp -> $B       |      | unreadable block |
  | "$C.label equals:" |      | unreadable block |

#### Scenario: A sentence with a block is another sentence
- **GIVEN** a vocabulary -> $V:
  ````
  name: signs
  version: v0
  text: |
    Kinds
      sign:
    Checks
      <sign> says <str>
      <sign> shows: <str>
  ````
- **AND** a specification -> $S:
  ````
  text: |
    Feature: signs
      Uses:
        signs v0

      Scenario: as the vocabulary has them
        Given a sign -> $A
        Then $A says "Open"
        And $A shows:
          ```
          Open
          ```

      Scenario: the other way round
        Given a sign -> $A
        Then $A shows "Open"
        And $A says:
          ```
          Open
          ```
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at              | word | cause        |
  |-----------------|------|--------------|
  | $A shows "Open" | Open | unknown word |
  | "$A says:"      | ":"  | unknown word |

### Requirement: A table under a step is a list
Rows between `|` directly under a step SHALL be read as the YAML list that they stand for, and that list is the last
value of the step. The first row has the names, and every other row is a mapping. An empty cell is YAML's null. A
comment in a cell is refused, since YAML would drop it. A line of dashes under the names is allowed and adds nothing.

#### Scenario: The list that a table stands for
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Scenario: with a line of dashes
      Given a lamp -> $A:
        ```
        timer:
          - {start: "18:00", end: null, watts: 40}
          - {start: "23:00", end: "", watts: 0}
        ```
      Then $A.timer equals:
        | start | end | watts |
        |-------|-----|-------|
        | 18:00 |     | 40    |
        | 23:00 | ""  | 0     |

    Scenario: without it
      Given a lamp with {timer: [{start: 18:00}]} -> $A
      Then $A.timer equals:
        | start |
        | 18:00 |

    Scenario: names without rows
      Given a lamp with {timer: []} -> $A
      Then $A.timer equals:
        | start |
        |-------|
  ````
- **WHEN** $S is run
- **THEN** $S passes

#### Scenario: Tables that can't be read
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Background:
      Given a lamp -> $A

    Scenario: a YAML mistake
      Then $A.timer equals:
        | start |
        |-------|
        | a: b  |

    Scenario: one name twice
      Then $A.timer equals:
        | start | start |
        |-------|-------|
        | 18:00 | 23:00 |

    Scenario: a comment
      Then $A.timer equals:
        | start      |
        |------------|
        | at dusk #2 |
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at                 | word | cause            |
  |--------------------|------|------------------|
  | "$A.timer equals:" |      | unreadable block |
  | "$A.timer equals:" |      | unreadable block |
  | "$A.timer equals:" |      | unreadable block |

### Requirement: A step can find a thing
A check whose pattern ends in `<new …>` SHALL look for the things that have the properties in the step, and fail when
there is none. A step can give a name to what it finds, and leaves `$result` as it was. If several things fit the name,
the scenario stops, since the step doesn't say which one is meant. In the opposite wording the check fails when there is
one, and a name is refused.

#### Scenario: None, one and several
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Background:
      Given a room -> $R
      And a room -> $Empty
      When $R gets a lamp with {watts: 40, label: Desk}
      And $R gets a lamp with {watts: 40, label: Shelf}

    Scenario: there is none
      Then $Empty doesn't have a lamp
      And $R doesn't have a lamp with {watts: 60}
      And $Empty has a lamp

    Scenario: only another one
      Then $R has a lamp with {watts: 60}

    Scenario: there is one
      Then $R has a lamp with {label: Shelf} -> $C
      And $C.watts equals 40
      And $R doesn't have a lamp with {label: Shelf}

    Scenario: several, without a name
      Then $R has a lamp with {watts: 40}

    Scenario: several, with a name
      Then $R has a lamp with {watts: 40} -> $C
  ````
- **WHEN** $S is run
- **THEN** $S.results equals:
  | scenario                | result                                  | at                                           |
  |-------------------------|-----------------------------------------|----------------------------------------------|
  | there is none           | isn't so                                | $Empty has a lamp                            |
  | only another one        | isn't so                                | '$R has a lamp with {watts: 60}'             |
  | there is one            | isn't so                                | "$R doesn't have a lamp with {label: Shelf}" |
  | several, without a name | passes                                  |                                              |
  | several, with a name    | "couldn't be answered: 2 things fit $C" | '$R has a lamp with {watts: 40} -> $C'       |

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

### Requirement: Nothing is passed over
A specification with a mistake SHALL be refused as a whole, and none of its steps run. A mistake is a step without a
meaning, a line that isn't a step where steps are, a scenario without a check, or a form that dialekt doesn't have yet.
Every mistake is named with its line, but lines that aren't steps come first: the steps are read once those are right.

#### Scenario: One mistake stops everything
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Scenario: right
      Given a lamp -> $A
      Then $A isn't lit

    Scenario: wrong
      Given a lamp -> $A
      Then the moon is full
  ````
- **WHEN** $S is run
- **THEN** $S is refused
- **AND** $S runs 0 steps

#### Scenario: A line that isn't a step comes before every other mistake
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Scenario: a misspelled keyword
      Given a lamp -> $A
      Adn $A is switched on
      Then the moon is full
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at                    | word | cause      |
  |-----------------------|------|------------|
  | Adn $A is switched on |      | stray line |

#### Scenario: What Gherkin would let pass
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Scenario: a misspelled keyword on the first line
      Givn a lamp -> $A
      And a room -> $R
      Then $R doesn't have a lamp

    Scenario Outline: examples, which dialekt doesn't have yet
      Given a lamp -> $A
      Then $A isn't lit

      Examples:
        | watts |
        | 40    |
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at                                                           | word | cause      |
  |--------------------------------------------------------------|------|------------|
  | Givn a lamp -> $A                                            |      | stray line |
  | "Scenario Outline: examples, which dialekt doesn't have yet" |      | stray line |
  | "Examples:"                                                  |      | stray line |

#### Scenario: A scenario that checks nothing
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Scenario: no check
      Given a lamp -> $A
      When $A is switched on
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at                   | word | cause         |
  |----------------------|------|---------------|
  | "Scenario: no check" |      | missing check |

### Requirement: Every scenario runs on its own
Every scenario SHALL run in a domain made for it, with no thing or name from another scenario. The steps of the
background come first in each. A scenario stops at its first failure. How a domain gets its answers is its own matter: it
can answer by itself, call code or ask another program. dialekt asks every domain the same things, and a specification
never shows which it is.

#### Scenario: A scenario begins with the background, and nothing else
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Background:
      Given a room -> $R

    Scenario: a lamp in the room
      When $R gets a lamp
      Then $R has a lamp

    Scenario: another room
      Then $R doesn't have a lamp
  ````
- **WHEN** $S is run
- **THEN** $S passes
- **AND** $S runs 5 steps

#### Scenario: It stops at the first failure
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Scenario: fails early
      Given a lamp -> $A
      Then $A is lit
      And $A isn't lit
  ````
- **WHEN** $S is run
- **THEN** $S doesn't pass
- **AND** $S runs 2 steps

### Requirement: An OpenSpec specification runs as it stands
dialekt SHALL run the scenarios in an OpenSpec `spec.md` as it runs those of a feature. The list under `Uses:` stands
in its Purpose, a requirement is a rule, a bullet that begins with a bold keyword is a step, and a code block or a
table under it belongs to that step. Below the Purpose, a heading of another form and a step outside a scenario are
refused. A mistake or a failure names its line in the `spec.md`.

#### Scenario: The scenarios of every requirement are run
- **GIVEN** a specification -> $S:
  ````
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
    - **GIVEN** a lamp -> $A:
      ```
      timer:
        - start: "18:00"
      ```
    - **THEN** $A.timer equals:
      | start |
      |-------|
      | 18:00 |
    - **AND** $A is lit
  ````
- **WHEN** $S is run
- **THEN** $S.results equals:
  | scenario                                | result   | at        |
  |-----------------------------------------|----------|-----------|
  | switched on                             | passes   |           |
  | a block and a table under their bullets | isn't so | $A is lit |
- **AND** $S.lines equals:
  ```
  [33]
  ```

#### Scenario: A heading or a step in the wrong form
- **GIVEN** a specification -> $S:
  ````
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
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at                                           | word | cause      |
  |----------------------------------------------|------|------------|
  | "- **THEN** a step above the first scenario" |      | stray line |
  | "##### Scenario: one mark too many"          |      | stray line |
  | "#### scenario: a small letter"              |      | stray line |
  | "### requirement: a small letter too"        |      | stray line |

### Requirement: A new thing's properties are a map
A step SHALL give the properties of a thing that it introduces or looks for as a YAML map: on its line, as in
`a lamp with {watts: 40}`, or as a block under it. Inside the braces a text needs no quotes, and a name without quotes
can stand for a whole value. Any other `$` before a letter or a digit has to be in quotes there. In a block it is always
text. A map that can't be read is an unreadable block, and a property that the kind doesn't have is an unknown word.

#### Scenario: On the line, in a block and held by a name
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Background:
      Given a lamp with {watts: 40, label: by the window} -> $A

    Scenario: a block
      Given a lamp -> $B:
        ```
        watts: 40
        label: by the window
        ```
      Then $B.watts equals $A.watts
      And $B.label equals $A.label

    Scenario: a name for a value
      When the label of $A is read -> $t
      And a lamp with {label: $t} -> $B
      Then $B.label equals "by the window"

    Scenario: a text that looks like a name
      Given a lamp with {label: "$t"} -> $B
      And a lamp -> $C:
        ```
        label: $t
        ```
      Then $B.label equals "$t"
      And $C.label equals "$t"

    Scenario: brackets and quotes in a text
      Given a lamp with {label: "a } b"} -> $B
      And a lamp with {label: the lamp's} -> $C
      Then $B.label equals "a } b"
      And $C.label equals "the lamp's"

    Scenario: days and times are texts
      Given a lamp with {label: 2026-11-08, timer: [09:30]} -> $B
      Then $B.label equals "2026-11-08"
      And $B.timer equals:
        ```
        - "09:30"
        ```

    Scenario: the thing that has them
      Given a room -> $R
      When $R gets a lamp with {watts: 60} -> $B
      Then $R has a lamp with {watts: 60} -> $C
      And $C.watts equals $B.watts
  ````
- **WHEN** $S is run
- **THEN** $S passes

#### Scenario: Maps that don't fit
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Scenario: one after the other
      Given a lamp with {colour: red}
      And a lamp with {label: Desk, left}
      And a lamp with {label: 40}
      And a lamp with {label: a: b}
      And a lamp with {watts: 40, watts: 60}
      And a lamp with {label: the label of $A}
      And a lamp with {timer: [$t]}
      And a lamp with watts 40
      And a lamp $A
      And a lamp with {label: $t}
      And a lamp:
        | label |
        | Desk  |
      Then 1 equals 1
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at                                     | word   | cause            |
  |----------------------------------------|--------|------------------|
  | "a lamp with {colour: red}"            | colour | unknown word     |
  | "a lamp with {label: Desk, left}"      | left   | unknown word     |
  | "a lamp with {label: 40}"              | "40"   | wrong kind       |
  | "a lamp with {label: a: b}"            |        | unreadable block |
  | "a lamp with {watts: 40, watts: 60}"   |        | unreadable block |
  | "a lamp with {label: the label of $A}" | $A     | unreadable block |
  | "a lamp with {timer: [$t]}"            | $t     | unreadable block |
  | a lamp with watts 40                   | watts  | unknown word     |
  | a lamp $A                              | $A     | unknown word     |
  | "a lamp with {label: $t}"              | $t     | unknown name     |
  | "a lamp:"                              |        | wrong kind       |

### Requirement: The latest result is $result
An action that gives a result, and a step that introduces a thing, SHALL leave it under the name `$result`, which stands
wherever a name can. It is always the latest one of the scenario, and a step that gives none leaves it as it was. Before
the first result, `$result` is an unknown name. A scenario can't give that name itself: there it is a taken name.

#### Scenario: The latest result
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Scenario: a result without a name of its own
      Given a lamp with {label: Desk} -> $A
      When the label of $A is read
      Then $result equals "Desk"

    Scenario: another result takes its place
      Given a lamp with {label: Desk} -> $A
      And a lamp with {label: Shelf} -> $B
      When the label of $A is read
      And the label of $B is read
      Then $result equals "Shelf"

    Scenario: a step that gives none leaves it as it was
      Given a lamp with {label: Desk} -> $A
      When the label of $A is read
      And $A is switched on
      Then $result equals "Desk"

    Scenario: a new thing is a result too
      Given a room
      When $result gets a lamp with {watts: 60}
      And $result is switched on
      Then $result is lit
      And $result.watts equals 60
  ````
- **WHEN** $S is run
- **THEN** $S passes

#### Scenario: No result to point at
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Scenario: no step has given one yet
      Then $result equals "Desk"

    Scenario: a lamp isn't a text
      Given a lamp with {label: Desk}
      Then $result equals "Desk"

    Scenario: a text isn't lit
      Given a lamp with {label: Desk} -> $A
      When the label of $A is read
      Then $result isn't lit

    Scenario: behind a step that can't be read
      Given a lamp with {colour: red}
      Then $result is lit
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at                          | word    | cause        |
  |-----------------------------|---------|--------------|
  | $result equals "Desk"       | $result | unknown name |
  | $result equals "Desk"       | $result | wrong kind   |
  | $result isn't lit           | $result | wrong kind   |
  | "a lamp with {colour: red}" | colour  | unknown word |

### Requirement: A step can give its result a name
A step that gives a result SHALL be able to end in an arrow and a name, before the colon if a block follows. The result
then has that name too, and keeps it when the next one comes. On a step that gives none, the arrow is an unknown word. In
a vocabulary the same arrow stands before the type or the kind that an action gives. An action has either such an arrow or
a `<new …>`, and a value is never new.

#### Scenario: A name that lasts
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Scenario: two results in one scenario
      Given a lamp with {label: Desk} -> $A
      And a lamp with {label: Shelf} -> $B
      When the label of $A is read -> $a
      And the label of $B is read -> $b
      Then $a equals "Desk"
      And $b equals "Shelf"
      And $result equals "Shelf"
  ````
- **WHEN** $S is run
- **THEN** $S passes

#### Scenario: The name stands before the colon
- **GIVEN** a vocabulary -> $V:
  ````
  name: lists
  version: v0
  text: |
    Actions
      the labels are sorted: <seq> -> <seq>
  ````
- **AND** a specification -> $S:
  ````
  text: |
    Feature: labels
      Uses:
        data v0
        lists v0

      Scenario: sorted
        When the labels are sorted -> $sorted:
          | label |
          | Shelf |
          | Desk  |
        Then $sorted equals $result
  ````
- **WHEN** $S is read
- **THEN** $S isn't refused

#### Scenario: Nothing to name, or a name that can't be given
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Scenario: an action that gives no result
      Given a lamp -> $A
      When $A is switched on -> $x
      Then $A is lit

    Scenario: a check
      Given a lamp -> $B
      Then $B isn't lit -> $x

    Scenario: only the language gives this name
      Given a lamp with {label: Desk} -> $D
      When the label of $D is read -> $result
      Then $result equals "Desk"

    Scenario: nor is it a name for a thing
      Given a lamp -> $result
      Then $result isn't lit
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at                                 | word    | cause        |
  |------------------------------------|---------|--------------|
  | $A is switched on -> $x            | ->      | unknown word |
  | $B isn't lit -> $x                 | ->      | unknown word |
  | the label of $D is read -> $result | $result | taken name   |
  | a lamp -> $result                  | $result | taken name   |

#### Scenario: Vocabularies that give a result in another way
- **GIVEN** a vocabulary -> $V:
  ````
  text: |
    Kinds
      lamp:
    Actions
      the label of <lamp> is read as <new str>
  ````
- **AND** a vocabulary -> $W:
  ````
  text: |
    Kinds
      lamp:
      room:
    Actions
      <room> gets <new lamp> -> <str>
  ````
- **AND** a vocabulary -> $X:
  ````
  text: |
    Kinds
      lamp:
    Checks
      <lamp> is bright -> <int>
  ````
- **THEN** $V isn't sound
- **AND** $W isn't sound
- **AND** $X isn't sound

### Requirement: A path leads into a thing or a value
`$A.label` SHALL stand wherever a value or a thing can, also in the braces of a new thing. It is the singular query of
JSONPath (RFC 9535), with a name for its root: `.` and a name, or a position from 0 on, as in `$A.spot.lenses[0].size`.
A name is a letter or `_`, then letters, digits and `_`, and no property has another. A part that can't be there is a
wrong kind. What a map or a seq holds is known only in the run: a query that gives nothing, or a value that doesn't fit,
stops the scenario.

#### Scenario: Into a thing, a map and a list
- **GIVEN** a specification -> $S:
  ````
  text: |
    Feature: a stage
      Uses:
        data v0
        stage v0

      Background:
        Given a lamp with {colour: red, spot: {width: 3, lenses: [{size: 40}, {size: 60}]}} -> $A

      Scenario: a property
        Then $A.colour equals "red"
        And $A.spot equals:
          ```
          {width: 3, lenses: [{size: 40}, {size: 60}]}
          ```

      Scenario: what a map and a list hold
        Then $A.spot.width equals 3
        And $A.spot.lenses[0].size equals 40
        And $A.spot.lenses[1].size equals 60
        And $A.spot.lenses[0] equals:
          ```
          {size: 40}
          ```

      Scenario: for a new thing
        Given a lamp with {colour: $A.colour, spot: $A.spot.lenses[1]} -> $B
        Then $B.colour equals "red"
        And $B.spot.size equals 60

      Scenario: a property that is a thing
        Given a rig with {front: $A}
        When $result.front is switched on
        Then $A is lit
        And $result.front.colour equals "red"
  ````
- **WHEN** $S is run
- **THEN** $S passes

#### Scenario: Paths that are refused before anything runs
- **GIVEN** a specification -> $S:
  ````
  text: |
    Feature: a stage
      Uses:
        data v0
        stage v0

      Scenario: known from the vocabulary
        Given a lamp with {colour: red, spot: {width: 3}} -> $A
        Then $A.color equals "red"
        And $A.colour.length equals 3
        And $A.colour[0] equals "r"
        And $A.spot[0] equals 3
        And $A.spot is lit
        And $B.colour equals "red"
        And the colour of $A equals "red"
        When a lamp -> $C.front
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at                            | word             | cause        |
  |-------------------------------|------------------|--------------|
  | $A.color equals "red"         | $A.color         | wrong kind   |
  | $A.colour.length equals 3     | $A.colour.length | wrong kind   |
  | $A.colour[0] equals "r"       | $A.colour[0]     | wrong kind   |
  | $A.spot[0] equals 3           | $A.spot[0]       | wrong kind   |
  | $A.spot is lit                | $A.spot          | wrong kind   |
  | $B.colour equals "red"        | $B               | unknown name |
  | the colour of $A equals "red" | the              | unknown word |
  | a lamp -> $C.front            | $C.front         | unknown word |

#### Scenario: Paths that give nothing, or something else
- **GIVEN** a specification -> $S:
  ````
  text: |
    Feature: a stage
      Uses:
        data v0
        stage v0

      Background:
        Given a lamp with {spot: {width: 3, lenses: [{size: 40}]}} -> $A

      Scenario: no such key
        Then $A.spot.height equals 3

      Scenario: in the opposite wording
        Then $A.spot.height doesn't equal 3

      Scenario: no such position
        Then $A.spot.lenses[1] doesn't equal 3

      Scenario: a name in a list
        Then $A.spot.lenses.size equals 40

      Scenario: behind a number
        Then $A.spot.width.unit equals 3

      Scenario: nothing for a new thing
        Given a lamp with {colour: $A.spot.colour}
        Then $A isn't lit

      Scenario: a number for a text
        Given a lamp with {colour: $A.spot.width}
        Then $A isn't lit

      Scenario: a number beside a text
        Then $A.spot.width equals "3"
  ````
- **WHEN** $S is run
- **THEN** $S.results equals:
  | scenario                | result                                                              | at                                     |
  |-------------------------|---------------------------------------------------------------------|----------------------------------------|
  | no such key             | "couldn't be answered: $A.spot has no height"                       | $A.spot.height equals 3                |
  | in the opposite wording | "couldn't be answered: $A.spot has no height"                       | $A.spot.height doesn't equal 3         |
  | no such position        | "couldn't be answered: $A.spot.lenses has no [1]"                   | $A.spot.lenses[1] doesn't equal 3      |
  | a name in a list        | "couldn't be answered: $A.spot.lenses has no size"                  | $A.spot.lenses.size equals 40          |
  | behind a number         | "couldn't be answered: $A.spot.width has no unit"                   | $A.spot.width.unit equals 3            |
  | nothing for a new thing | "couldn't be done: $A.spot has no colour"                           | 'a lamp with {colour: $A.spot.colour}' |
  | a number for a text     | "couldn't be done: $A.spot.width is an int, and a str belongs here" | 'a lamp with {colour: $A.spot.width}'  |
  | a number beside a text  | "couldn't be answered: an int can't be compared with a str"         | $A.spot.width equals "3"               |

#### Scenario: The rest of JSONPath
- **GIVEN** a specification -> $S:
  ````
  scenarios: |
    Scenario: several places, from the end, and a name in quotes
      Given a lamp with {timer: [{at: 18:00}]} -> $A
      Then $A.timer[*] equals 1
      And $A.timer[0:1] equals 1
      And $A.timer[-1] equals 1
      And $A.timer[01] equals 1
      And $A.timer[0]["at"] equals "18:00"
      And $A..at equals "18:00"
      When a lamp with {label: $A.timer[-1]}
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at                                  | word     | cause            |
  |-------------------------------------|----------|------------------|
  | "$A.timer[*] equals 1"              | "[*]"    | unknown word     |
  | "$A.timer[0:1] equals 1"            | "[0"     | unknown word     |
  | "$A.timer[-1] equals 1"             | "[-1]"   | unknown word     |
  | "$A.timer[01] equals 1"             | "[01]"   | unknown word     |
  | '$A.timer[0]["at"] equals "18:00"'  | "["      | unknown word     |
  | '$A..at equals "18:00"'             | ..at     | unknown word     |
  | "a lamp with {label: $A.timer[-1]}" | $A.timer | unreadable block |

#### Scenario: A property with another name
- **GIVEN** a vocabulary -> $V:
  ````
  text: |
    Kinds
      lamp: max watts <int>
  ````
- **AND** a vocabulary -> $W:
  ````
  text: |
    Kinds
      lamp: max-watts <int>
  ````
- **AND** a vocabulary -> $X:
  ````
  text: |
    Kinds
      lamp: max_watts <int>
  ````
- **THEN** $V isn't sound
- **AND** $W isn't sound
- **AND** $X is sound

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
