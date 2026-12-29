## ADDED Requirements

### Requirement: A choice is one of some words
A `choice` under `values` SHALL list the words that can stand at its place, each with the value that the function gets
for it. In a list, and without a value in a map, a word stands for itself. A step has the word as it is, without quotes,
and no name can stand there, since the word decides how the step reads. Two words can have the same value. A choice
stands only in a sentence, and not in a block, a field or a result.

#### Scenario: The vocabulary of beacons
- **WHEN** the vocabulary "beacons v0" is read -> $v
- **THEN** $v equals:
  ````
  language: beacons
  version: v0
  about: Lamps on a coast.
  values:
    - name: is
      means: Whether it is so.
      choice: {is: true, isn't: false}
    - name: lit
      means: Whether it shines.
      choice: {on: true, off: false, lit: true, unlit: false}
    - name: colour
      means: What it shows to a ship.
      choice: [red, green]
  kinds:
    - name: beacon
      means: A lamp that shows a colour. A new one is dark.
      fields: {colour: str}
      calls: add_beacon(colour)
      reads: read_beacon(beacon, field)
  actions:
    - sentence: <beacon> is turned <lit>
      means: It shines from then on, or doesn't.
      calls: turn(beacon, lit)
    - sentence: <beacon> is turned to <colour>
      means: It shows that colour from then on.
      calls: show(beacon, colour)
  checks:
    - sentence: <beacon> <is> <lit>
      means: It shines, or doesn't.
      calls: check_lit(beacon, is, lit)
    - sentence: <beacon> <is> <colour>
      means: It shows that colour.
      calls: check_colour(beacon, colour, is)
  ````

#### Scenario: The function gets what the word stands for
- **GIVEN** a specification: -> $S
  ````
  text: |
    Feature: beacons
      Uses:
        data v0
        beacons v0

      Background:
        Given a beacon -> $A
        When $A is turned on
        And $A is turned to green

      Scenario: words with the same value
        Then $A is on
        And $A is lit
        And $A isn't off
        And $A isn't unlit

      Scenario: a word that stands for itself
        Then $A.colour equals "green"
        And $A is green
        And $A isn't red

      Scenario: on, and said to be unlit
        Then $A is unlit

      Scenario: on, and said not to be
        Then $A isn't on

      Scenario: green, and said to be red
        Then $A is red
  ````
- **WHEN** $S is run
- **THEN** $S.results equals:
  | scenario                     | result   | at          |
  |------------------------------|----------|-------------|
  | words with the same value    | passes   |             |
  | a word that stands for itself | passes   |             |
  | on, and said to be unlit     | isn't so | $A is unlit |
  | on, and said not to be       | isn't so | $A isn't on |
  | green, and said to be red    | isn't so | $A is red   |

#### Scenario: What can't stand for a word
- **GIVEN** a specification: -> $S
  ````
  text: |
    Feature: beacons
      Uses:
        beacons v0

      Scenario: a beacon
        Given a beacon with {colour: red} -> $A
        When $A is turned to blue
        And $A is turned to "red"
        And $A is turned to $A.colour
        And $A is turned true
        Then $A is on
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at                        | word      | cause        |
  |---------------------------|-----------|--------------|
  | $A is turned to blue      | blue      | unknown word |
  | '$A is turned to "red"'   | red       | unknown word |
  | $A is turned to $A.colour | $A.colour | unknown word |
  | $A is turned true         | "true"    | unknown word |

#### Scenario: Choices with a flaw
- **WHEN** each page is read: -> $flaws
  | entries                                                                                                                                         |
  |-------------------------------------------------------------------------------------------------------------------------------------------------|
  | '{values: [{name: side, means: Where it is., choice: []}]}'                                                                                     |
  | '{values: [{name: side, means: Where it is., choice: left}]}'                                                                                   |
  | '{values: [{name: side, means: Where it is., choice: [left, left]}]}'                                                                           |
  | '{values: [{name: side, means: Where it is., choice: [left, <int>]}]}'                                                                          |
  | '{values: [{name: side, means: Where it is., choice: [left, right], type: str}]}'                                                               |
  | '{values: [{name: side, means: Where it is., choice: [left, right]}], kinds: [{name: door, means: A way in., fields: {side: side}}]}'           |
  | '{values: [{name: side, means: Where it is., choice: [left, right]}], actions: [{sentence: it turns <side>, means: It turns., calls: turn()}]}' |
  | '{actions: [{sentence: "it turns [left]", means: It turns., calls: turn()}]}'                                                                   |
- **THEN** $flaws equals:
  | at              | word     | flaw                |
  |-----------------|----------|---------------------|
  | side            | choice   | missing             |
  | side            | choice   | unreadable page     |
  | side            | left     | taken name          |
  | side            | <int>    | unreadable name     |
  | side            | type     | unknown key         |
  | door            | side     | unknown type        |
  | it turns <side> | side     | wrong arguments     |
  | it turns [left] | "[left]" | unreadable sentence |

#### Scenario: A word of a choice that is a word of another sentence
- **GIVEN** a vocabulary: -> $V
  ````
  entries: |
    values:
      - name: side
        means: Where it is.
        choice: [left, right]
    actions:
      - sentence: it turns <side>
        means: It turns to that side.
        calls: turn(side)
      - sentence: it turns left
        means: It turns to the left.
        calls: turn_left()
  ````
- **AND** a vocabulary: -> $W
  ````
  entries: |
    values:
      - name: side
        means: Where it is.
        choice: {left: , right: }
    actions:
      - sentence: it turns <side>
        means: It turns to that side.
        calls: turn(side)
      - sentence: it turns back
        means: It turns round.
        calls: turn_back()
  ````
- **THEN** $V isn't sound
- **AND** $W is sound

### Requirement: A check that finds a thing can say that there is none
A check that finds a thing SHALL have at most one choice of true and false, such as `<has>` for "has" and "doesn't
have". Its function doesn't get that one, since it gives all that it finds either way. With true the check holds when
something is found, and with false when nothing is. Every other choice is passed on as elsewhere.

#### Scenario: A choice in a check that finds a thing
- **WHEN** each page is read: -> $flaws
  | entries                                                                                                                                                                                                                                                 |
  |---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------|
  | '{values: [{name: has, means: Whether it is there., choice: {has: true, lacks: false}}], kinds: [{name: door, means: A way in., calls: add_door()}], checks: [{sentence: it <has> <new door>, means: It is there., calls: "find(has, door)"}]}'         |
  | '{values: [{name: has, means: Whether it is there., choice: {has: true, lacks: false}}], kinds: [{name: door, means: A way in., calls: add_door()}], checks: [{sentence: it <has> or <other:has> <new door>, means: It is there., calls: find(door)}]}' |
- **THEN** $flaws equals:
  | at                                 | word | flaw                |
  |------------------------------------|------|---------------------|
  | it <has> <new door>                | has  | wrong arguments     |
  | it <has> or <other:has> <new door> | door | unreadable sentence |

## MODIFIED Requirements

### Requirement: A domain brings a vocabulary
A domain SHALL bring a vocabulary as a page in YAML: `language`, `version`, `about`, and lists of `values`, `kinds`,
`actions` and `checks`. A value or a kind has a `name`, and a kind has `fields`. An action or a check has a `sentence`.
In it, `<lamp>` points at a thing, `<new lamp>` introduces one, and `<is>` can stand for "is" and "isn't". `takes` says
what stands under the step, and `gives` what an action gives. A kind that is brought twice, or used and not brought, is
refused.

#### Scenario: The vocabularies that the examples use
- **WHEN** the vocabulary "lamps v0" is read -> $l
- **THEN** $l equals:
  ````
  language: lamps
  version: v0
  about: Lamps that can be switched on.
  values:
    - name: is
      means: Whether it is so.
      choice: {is: true, isn't: false}
  kinds:
    - name: lamp
      means: Something that shines when it is switched on.
      fields: {watts: number, label: str, timer: seq(any)}
      calls: add_lamp(watts, label, timer)
      reads: read_lamp(lamp, field)
  actions:
    - sentence: <lamp> is switched on
      means: It is lit from then on.
      calls: switch_on(lamp)
    - sentence: <lamp> gets lost
      means: It can't be asked or switched on any more.
      calls: lose(lamp)
    - sentence: the label of <lamp> is read
      gives: str
      means: Gives the text on it.
      calls: read_label(lamp)
  checks:
    - sentence: <lamp> <is> lit
      means: It has been switched on.
      calls: check_lit(lamp, is)
  ````
- **WHEN** the vocabulary "rooms v0" is read -> $r
- **THEN** $r equals:
  ````
  language: rooms
  version: v0
  about: Rooms and the lamps in them.
  values:
    - name: has
      means: Whether it is there.
      choice: {has: true, doesn't have: false}
  kinds:
    - name: room
      means: A place that has the lamps it got.
      fields: {label: str}
      calls: add_room(label)
      reads: read_room(room, field)
  actions:
    - sentence: <room> gets <new lamp>
      means: The lamp is in the room from then on.
      calls: put_lamp(room, lamp)
  checks:
    - sentence: <room> <has> <new lamp>
      means: The room got a lamp with these properties.
      calls: find_lamps(room, lamp)
  ````
- **WHEN** the vocabulary "stage v0" is read -> $s
- **THEN** $s equals:
  ````
  language: stage
  version: v0
  about: Coloured lamps on a stage.
  values:
    - name: is
      means: Whether it is so.
      choice: {is: true, isn't: false}
  kinds:
    - name: lamp
      means: Something that shines when it is switched on.
      fields: {colour: str, spot: map(any)}
      calls: add_lamp(colour, spot)
      reads: read_lamp(lamp, field)
    - name: rig
      means: What a lamp hangs from.
      fields: {front: lamp}
      calls: add_rig(front)
      reads: read_rig(rig, field)
  actions:
    - sentence: <lamp> is switched on
      means: It is lit from then on.
      calls: switch_on(lamp)
  checks:
    - sentence: <lamp> <is> lit
      means: It has been switched on.
      calls: check_lit(lamp, is)
  ````
- **WHEN** the vocabulary "data v0" is read -> $d
- **THEN** $d equals:
  ````
  language: data
  version: v0
  about: Values, and how they compare.
  values:
    - name: equals
      means: Whether they are the same.
      choice: {equals: true, doesn't equal: false}
    - name: is
      means: Whether it is so.
      choice: {is: true, isn't: false}
  checks:
    - sentence: <one:value> <equals> <other:value>
      means: Both are the same, piece by piece.
      calls: compare(one, other, equals)
    - sentence: <one:value> <equals>
      takes: other:value
      means: Both are the same, piece by piece.
      calls: compare(one, other, equals)
    - sentence: <list:seq(any)> <is> empty
      means: It has no element.
      calls: check_empty(list, is)
  ````

#### Scenario: The vocabulary that these scenarios are written in
- **WHEN** the vocabulary "dialekt v0" is read -> $v
- **THEN** $v equals:
  ````
  language: dialekt
  version: v0
  about: The language itself, and what it makes of a specification.
  values:
    - name: is
      means: Whether it is so.
      choice: {is: true, isn't: false}
    - name: passes
      means: Whether it passes.
      choice: {passes: true, doesn't pass: false}
  kinds:
    - name: vocabulary
      means: A page in YAML, with the code behind it.
      fields: {text: str, entries: str, functions: seq(str), flaws: seq(any)}
      calls: add_vocabulary(text, entries, functions, flaws)
      reads: read_vocabulary(vocabulary, field)
    - name: specification
      means: A text that dialekt reads and runs.
      fields:
        text: str
        scenarios: str
        openspec_text: str
        mistakes: seq(any)
        results: seq(any)
        shown_values: seq(any)
        lines: seq(any)
      calls: add_specification(text, scenarios, openspec_text, mistakes, results, shown_values, lines)
      reads: read_specification(specification, field)
  actions:
    - sentence: the vocabulary <str> is read
      gives: map(any)
      means: Gives its page.
      calls: read_page(str)
    - sentence: each page is read
      takes: pages:seq(any)
      gives: seq(any)
      means: Gives the first flaw of each.
      calls: read_pages(pages)
    - sentence: <specification> is read
      means: Its mistakes are found, and nothing runs.
      calls: check(specification)
    - sentence: <specification> is run
      means: Its scenarios run, if there is no mistake in it.
      calls: run(specification)
  checks:
    - sentence: <vocabulary> <is> sound
      means: dialekt can use it.
      calls: check_sound(vocabulary, is)
    - sentence: <specification> <is> refused
      means: It has a mistake.
      calls: check_refused(specification, is)
    - sentence: <specification> <passes>
      means: All its scenarios pass.
      calls: check_passing(specification, passes)
    - sentence: <specification> runs <int> steps
      means: So many steps were run in all.
      calls: runs_steps(specification, int)
  ````

### Requirement: A list can be empty
`data v0` SHALL bring the check `<list:seq(any)> <is> empty`. A list is empty when it has no element. A null, a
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
    values:
      - name: is
        means: Whether it is so.
        choice: {is: true, isn't: false}
    kinds:
      - name: box
        means: Something to put things in.
        calls: add_box()
    checks:
      - sentence: <box> <is> empty
        means: Nothing is in it.
        calls: check_empty(box, is)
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
