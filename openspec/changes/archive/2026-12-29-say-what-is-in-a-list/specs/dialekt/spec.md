## ADDED Requirements

### Requirement: A type says what is in a list
Wherever a type stands on a page, a list SHALL say what is in it: `seq(int)` for one of YAML's types, `seq(line)` for a
value that stands further up, or `seq(any)`. A map is `map(any)`, or a value with `fields`. A list or a map in a list
gets a name of its own under `values`. A place for a `seq(any)` takes every list. An item of another type is told like a
misspelled field: before anything runs where it is written, and in the run where a step gives it.

#### Scenario: Lists of texts, of a value and of anything
- **GIVEN** a vocabulary: -> $V
  ````
  text: |
    language: labels
    version: v0
    about: Labels for lamps.
    values:
      - name: label
        means: A text and its colour.
        fields: {text: str, colour: str}
    actions:
      - sentence: labels are made for
        takes: names:seq(str)
        gives: seq(label)
        means: Gives a white label for each name.
        calls: make_labels(names)
  ````
- **AND** a specification: -> $S
  ````
  text: |
    Feature: labels
      Uses:
        data v0
        labels v0

      Scenario: a place for any list takes a list of labels
        When labels are made for: -> $labels
          ```
          [Hall, Desk]
          ```
        Then $labels isn't empty

      Scenario: an item of another type
        When labels are made for:
          ```
          [Hall, 40]
          ```
        Then $result isn't empty

      Scenario: a misspelled field of an item
        When labels are made for:
          ```
          [Hall]
          ```
        Then $result[0].color equals "white"
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at                                | word               | cause      |
  |-----------------------------------|--------------------|------------|
  | "labels are made for:"            | "40"               | wrong kind |
  | '$result[0].color equals "white"' | "$result[0].color" | wrong kind |

#### Scenario: Types with a flaw
- **WHEN** each page is read: -> $flaws
  | entries                                                                                 |
  |-----------------------------------------------------------------------------------------|
  | '{values: [{name: names, means: x, type: seq}]}'                                        |
  | '{values: [{name: spot, means: x, type: map}]}'                                         |
  | '{values: [{name: spot, means: x, type: map(str)}]}'                                    |
  | '{values: [{name: rows, means: x, type: seq(seq(int))}]}'                               |
  | '{kinds: [{name: lamp, means: x}], values: [{name: lamps, means: x, type: seq(lamp)}]}' |
  | '{checks: [{sentence: <seq(any)> is long, means: x, calls: is_long(list)}]}'            |
- **THEN** $flaws equals:
  | at                 | word     | flaw            |
  |--------------------|----------|-----------------|
  | names              | seq      | unknown type    |
  | spot               | map      | unknown type    |
  | spot               | map(str) | unknown type    |
  | rows               | seq(int) | unknown type    |
  | lamps              | lamp     | unknown type    |
  | <seq(any)> is long | seq(any) | unreadable name |

## MODIFIED Requirements

### Requirement: A value is YAML, wherever it stands
A value has one of YAML's types: str, int, float, bool, seq or map. It SHALL mean the same on the step's line, in a
table cell and in a block. On the line a str stands in quotes, and a seq or a map stands only in a new thing's
properties. A block is one YAML document and the last value of its step, whose sentence then ends in `:`. What JSON
can't hold, such as `.nan`, is refused.

#### Scenario: The same value in other forms
- **GIVEN** a specification: -> $S
  ````
  scenarios: |
    Scenario: a number in a block
      Given a lamp: -> $A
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
      Given a lamp: -> $A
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
- **GIVEN** a specification: -> $S
  ````
  scenarios: |
    Background:
      Given a lamp: -> $A
        ```
        label: |
          Desk
            "by the window"
        ```
      And a lamp: -> $B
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
- **GIVEN** a specification: -> $S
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
      Given a lamp: -> $A
        ```
        timer:
          - .nan
        ```
      And a lamp: -> $B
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
  | "a lamp: -> $A"    |      | unreadable block |
  | "a lamp: -> $B"    |      | unreadable block |
  | a lamp -> $A       |      | unreadable block |
  | a lamp -> $B       |      | unreadable block |
  | "$C.label equals:" |      | unreadable block |

#### Scenario: A sentence with a block is another sentence
- **GIVEN** a vocabulary: -> $V
  ````
  text: |
    language: signs
    version: v0
    about: Texts on a wall.
    kinds:
      - name: sign
        means: Something with a text on it.
        calls: add_sign()
    checks:
      - sentence: <sign> says <str>
        means: The text on it is this one.
        calls: says(sign, str)
      - sentence: <sign> shows
        takes: str
        means: The text on it is this one.
        calls: shows(sign, str)
  ````
- **AND** a specification: -> $S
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

### Requirement: A list can be empty
`data v0` SHALL bring the check `<list:seq(any)> [is | isn't] empty`. A list is empty when it has no element. A null, a
text and a map have no such answer.

#### Scenario: Lists with and without elements
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a vocabulary: -> $V
  ````
  text: |
    language: boxes
    version: v0
    about: Things to put things in.
    kinds:
      - name: box
        means: Something to put things in.
        calls: add_box()
    checks:
      - sentence: <box> [is | isn't] empty
        means: Nothing is in it.
        calls: is_empty(box)
  ````
- **AND** a specification: -> $S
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

### Requirement: A value says what is in it
One of the `values` on a page SHALL have a `type`, one of YAML's, or `fields`. With `fields` it is a map with those keys
and no other. A field has a type of YAML's or a value that stands further up on the page, so it is never a thing. It can
be left out or be null. A misspelled field in a path or a block is told before anything runs, and one in what a step
gives when the step gives it.

#### Scenario: The vocabulary of bills
- **WHEN** the vocabulary "bills v0" is read -> $v
- **THEN** $v equals:
  ````
  language: bills
  version: v0
  about: What lamps cost to burn.
  values:
    - name: line
      means: What one lamp costs.
      fields: {lamp: str, price: int, hours: float}
    - name: lines
      means: A line for each lamp.
      type: seq(line)
    - name: bill
      means: What all lamps cost together, and the day it was paid.
      fields: {total: int, lines: lines, paid: str}
  actions:
    - sentence: the lamps are billed for
      takes: lines
      gives: bill
      means: Gives a bill that isn't paid, with the prices added up.
      calls: make_bill(lines)
    - sentence: a bill is copied from
      takes: copied:map(any)
      gives: bill
      means: Gives the map as it is, also if it isn't a bill. It stands for code with a mistake in it.
      calls: copy_bill(copied)
  ````

#### Scenario: The value as a whole, and what is in it
- **GIVEN** a specification: -> $S
  ````
  text: |
    Feature: bills
      Uses:
        data v0
        bills v0

      Background:
        When the lamps are billed for: -> $bill
          | lamp | price | hours |
          | Hall | 30    | 2.5   |
          | Desk | 10    |       |

      Scenario: a field, and a field of an item
        Then $bill.total equals 40
        And $bill.lines[1].lamp equals "Desk"

      Scenario: the whole
        Then $bill equals:
          ```
          total: 40
          lines: [{lamp: Hall, price: 30, hours: 2.5}, {lamp: Desk, price: 10, hours: null}]
          paid: null
          ```

      Scenario: a null
        Then $bill.paid equals null
        And $bill.lines[1].hours equals null

      Scenario: it stays as it was given
        When the lamps are billed for:
          | lamp | price |
          | Sofa | 5     |
        Then $result.total equals 5
        And $bill.total equals 40

      Scenario: a field that is left out
        When a bill is copied from: -> $copy
          ```
          {total: 40}
          ```
        Then $copy equals:
          ```
          {total: 40}
          ```
  ````
- **WHEN** $S is run
- **THEN** $S passes

#### Scenario: What is told before anything runs
- **GIVEN** a specification: -> $S
  ````
  text: |
    Feature: bills
      Uses:
        data v0
        bills v0

      Scenario: misspelled, and of another type
        When the lamps are billed for: -> $bill
          | lamp | price |
          | Hall | 30    |
        And the lamps are billed for: -> $other
          | lamp | prise |
          | Hall | 30    |
        And the lamps are billed for: -> $third
          | lamp | price |
          | Hall | "30"  |
        Then $bill.totl equals 30
        And $bill.lines[0].prise equals 30
        And $bill.lines.price equals 30
        And $bill.total equals "30"
        And $bill.lines[0].lamp.length equals 4
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at                                    | word                         | cause        |
  |---------------------------------------|------------------------------|--------------|
  | "the lamps are billed for: -> $other" | prise                        | unknown word |
  | "the lamps are billed for: -> $third" | "30"                         | wrong kind   |
  | $bill.totl equals 30                  | $bill.totl                   | wrong kind   |
  | $bill.lines[0].prise equals 30        | "$bill.lines[0].prise"       | wrong kind   |
  | $bill.lines.price equals 30           | $bill.lines.price            | wrong kind   |
  | $bill.total equals "30"               | "30"                         | wrong kind   |
  | $bill.lines[0].lamp.length equals 4   | "$bill.lines[0].lamp.length" | wrong kind   |

#### Scenario: What is told in the run
- **GIVEN** a specification: -> $S
  ````
  text: |
    Feature: bills
      Uses:
        data v0
        bills v0

      Scenario: a field that the page doesn't have
        When a bill is copied from:
          ```
          {totl: 40}
          ```
        Then 1 equals 1

      Scenario: a field of another type, in an item
        When a bill is copied from:
          ```
          {lines: [{price: 30}, {price: "10"}]}
          ```
        Then 1 equals 1

      Scenario: a path to a field that was left out
        When a bill is copied from:
          ```
          {total: 40}
          ```
        Then $result.paid equals null

      Scenario: a position behind the end
        When a bill is copied from:
          ```
          {lines: []}
          ```
        Then $result.lines[0].price equals 30
  ````
- **WHEN** $S is run
- **THEN** $S.results equals:
  | scenario                            | result                                                                                                                  | at                                 |
  |-------------------------------------|-------------------------------------------------------------------------------------------------------------------------|------------------------------------|
  | a field that the page doesn't have  | "couldn't be done: the module gave something else than the page says: a bill has no totl"                               | "a bill is copied from:"           |
  | a field of another type, in an item | "couldn't be done: the module gave something else than the page says: lines[1].price is a str, and an int belongs here" | "a bill is copied from:"           |
  | a path to a field that was left out | "couldn't be answered: $result has no paid"                                                                             | $result.paid equals null           |
  | a position behind the end           | "couldn't be answered: $result.lines has no [0]"                                                                        | "$result.lines[0].price equals 30" |

#### Scenario: Fields and items with a flaw
- **WHEN** each page is read: -> $flaws
  | entries                                                                                           |
  |---------------------------------------------------------------------------------------------------|
  | '{kinds: [{name: lamp, means: x}], values: [{name: bill, means: x, fields: {lamp: lamp}}]}'       |
  | '{values: [{name: bill, means: x, fields: {lines: lines}}, {name: lines, means: x, type: seq(str)}]}' |
  | '{values: [{name: bill, means: x, type: seq(bill)}]}'                                                 |
  | '{values: [{name: bill, means: x, fields: {due day: str}}]}'                                      |
  | '{values: [{name: bill, means: x, type: map, fields: {total: int}}]}'                             |
  | '{values: [{name: bill, means: x, fields: {total: int}, items: str}]}'                            |
  | '{values: [{name: bill, means: x}]}'                                                              |
- **THEN** $flaws equals:
  | at   | word    | flaw            |
  |------|---------|-----------------|
  | bill | lamp    | unknown type    |
  | bill | lines   | unknown type    |
  | bill | bill    | unknown type    |
  | bill | due day | unreadable name |
  | bill | type    | unknown key     |
  | bill | items   | unknown key     |
  | bill | type    | missing         |
