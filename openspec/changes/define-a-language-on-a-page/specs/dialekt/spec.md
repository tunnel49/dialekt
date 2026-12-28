## MODIFIED Requirements

### Requirement: A domain brings a vocabulary
A domain SHALL bring a vocabulary as a page in YAML: `language`, `version`, `about`, `values`, `kinds`, `actions` and
`checks`. A kind has `fields`, its properties. An action or a check is a sentence. In it, `<lamp>` points at a thing,
`<new lamp>` introduces one, and `[is | isn't]` holds a wording and its opposite. `block` says what stands under the
step, and `gives` what an action gives. A kind that is brought twice, or used and not brought, is refused.

#### Scenario: The vocabularies that the examples use
- **WHEN** the vocabulary "lamps v0" is read -> $l
- **THEN** $l equals:
  ````
  language: lamps
  version: v0
  about: Lamps that can be switched on.
  kinds:
    lamp:
      means: Something that shines when it is switched on.
      fields: {watts: number, label: str, timer: seq}
      calls: add_lamp(watts, label, timer)
      reads: read_lamp(lamp, field)
  actions:
    <lamp> is switched on:
      means: It is lit from then on.
      calls: switch_on(lamp)
    <lamp> gets lost:
      means: It can't be asked or switched on any more.
      calls: lose(lamp)
    the label of <lamp> is read:
      means: Gives the text on it.
      gives: str
      calls: read_label(lamp)
  checks:
    <lamp> [is | isn't] lit:
      means: It has been switched on.
      calls: is_lit(lamp)
  ````
- **WHEN** the vocabulary "rooms v0" is read -> $r
- **THEN** $r equals:
  ````
  language: rooms
  version: v0
  about: Rooms and the lamps in them.
  kinds:
    room:
      means: A place that has the lamps it got.
      fields: {label: str}
      calls: add_room(label)
      reads: read_room(room, field)
  actions:
    <room> gets <new lamp>:
      means: The lamp is in the room from then on.
      calls: put_lamp(room, lamp)
  checks:
    <room> [has | doesn't have] <new lamp>:
      means: The room got a lamp with these properties.
      calls: find_lamps(room, lamp)
  ````
- **WHEN** the vocabulary "stage v0" is read -> $s
- **THEN** $s equals:
  ````
  language: stage
  version: v0
  about: Coloured lamps on a stage.
  kinds:
    lamp:
      means: Something that shines when it is switched on.
      fields: {colour: str, spot: map}
      calls: add_lamp(colour, spot)
      reads: read_lamp(lamp, field)
    rig:
      means: What a lamp hangs from.
      fields: {front: lamp}
      calls: add_rig(front)
      reads: read_rig(rig, field)
  actions:
    <lamp> is switched on:
      means: It is lit from then on.
      calls: switch_on(lamp)
  checks:
    <lamp> [is | isn't] lit:
      means: It has been switched on.
      calls: is_lit(lamp)
  ````
- **WHEN** the vocabulary "data v0" is read -> $d
- **THEN** $d equals:
  ````
  language: data
  version: v0
  about: Values, and how they compare.
  checks:
    <one:value> [equals | doesn't equal] <other:value>:
      means: Both are the same, piece by piece.
      calls: equals(one, other)
    <one:value> [equals | doesn't equal]:
      means: Both are the same, piece by piece.
      block: other:value
      calls: equals(one, other)
    <seq> [is | isn't] empty:
      means: It has no element.
      calls: is_empty(seq)
  ````

#### Scenario: The vocabulary that these scenarios are written in
- **WHEN** the vocabulary "dialekt v0" is read -> $v
- **THEN** $v equals:
  ````
  language: dialekt
  version: v0
  about: The language itself, and what it makes of a specification.
  kinds:
    vocabulary:
      means: A page in YAML, with the code behind it.
      fields: {text: str, entries: str, functions: seq, flaws: seq}
      calls: add_vocabulary(text, entries, functions, flaws)
      reads: read_vocabulary(vocabulary, field)
    specification:
      means: A text that dialekt reads and runs.
      fields:
        text: str
        scenarios: str
        openspec_text: str
        mistakes: seq
        results: seq
        shown_values: seq
        lines: seq
      calls: add_specification(text, scenarios, openspec_text, mistakes, results, shown_values, lines)
      reads: read_specification(specification, field)
  actions:
    the vocabulary <str> is read:
      means: Gives its page.
      gives: map
      calls: read_page(str)
    each page is read:
      means: Gives the first flaw of each.
      block: seq
      gives: seq
      calls: read_pages(seq)
    <specification> is read:
      means: Its mistakes are found, and nothing runs.
      calls: check(specification)
    <specification> is run:
      means: Its scenarios run, if there is no mistake in it.
      calls: run(specification)
  checks:
    <vocabulary> [is | isn't] sound:
      means: dialekt can use it.
      calls: is_sound(vocabulary)
    <specification> [is | isn't] refused:
      means: It has a mistake.
      calls: is_refused(specification)
    <specification> [passes | doesn't pass]:
      means: All its scenarios pass.
      calls: passes(specification)
    <specification> runs <int> steps:
      means: So many steps were run in all.
      calls: runs_steps(specification, int)
  ````

### Requirement: A specification names its vocabularies
A specification SHALL list the vocabularies that its sentences come from, under a line `Uses:` above its first scenario:
on each line a name and a version. The list stands once and ends at a blank line. Two vocabularies on the list clash
when they bring the same kind or could claim the same sentence, whether the specification uses it or not. A vocabulary
can use a kind that another one on the list brings. A mistake in the list is told before any step is read.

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
  text: |
    language: torches
    version: v0
    about: Lights to carry.
    kinds:
      torch:
        means: A light to carry.
        calls: add_torch()
    actions:
      <torch> is switched on:
        means: It is lit from then on.
        calls: switch_on(torch)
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
  text: |
    language: offices
    version: v0
    about: Places to work in.
    kinds:
      office:
        means: A place to work in.
        fields: {floor: int, label: str}
        calls: add_office(floor, label)
        reads: read_office(office, field)
    checks:
      <office> [is | isn't] open:
        means: Somebody can go in.
        calls: is_open(office)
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
  entries: |
    kinds:
      lamp:
        means: Something that shines when it is switched on.
        fields: {max watts: int}
        calls: add_lamp(max watts)
        reads: read_lamp(lamp, field)
  ````
- **AND** a vocabulary -> $W:
  ````
  entries: |
    kinds:
      lamp:
        means: Something that shines when it is switched on.
        fields: {max-watts: int}
        calls: add_lamp(max-watts)
        reads: read_lamp(lamp, field)
  ````
- **AND** a vocabulary -> $X:
  ````
  entries: |
    kinds:
      lamp:
        means: Something that shines when it is switched on.
        fields: {max_watts: int}
        calls: add_lamp(max_watts)
        reads: read_lamp(lamp, field)
  ````
- **THEN** $V isn't sound
- **AND** $W isn't sound
- **AND** $X is sound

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
  text: |
    language: signs
    version: v0
    about: Texts on a wall.
    kinds:
      sign:
        means: Something with a text on it.
        calls: add_sign()
    checks:
      <sign> says <str>:
        means: The text on it is this one.
        calls: says(sign, str)
      <sign> shows:
        means: The text on it is this one.
        block: str
        calls: shows(sign, str)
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

### Requirement: A step has exactly one meaning
A vocabulary in which one clause can be read in two ways SHALL be refused before anything runs, wherever the two
readings come from: an action, a check, or the introduction of a thing. A name in a clause can stand for a thing of any
kind. A step that fits no pattern is a mistake that names the word where it went wrong. Neither the keyword nor the
steps around it change what a step means, but a step under Then that isn't a check is refused.

#### Scenario: One clause, two patterns
- **GIVEN** a vocabulary -> $V:
  ````
  entries: |
    kinds:
      lamp:
        means: Something that shines when it is switched on.
        fields: {watts: int}
        calls: add_lamp(watts)
        reads: read_lamp(lamp, field)
      room:
        means: A place that has the lamps it got.
        calls: add_room()
    actions:
      <room> gets <new lamp>:
        means: The lamp is in the room from then on.
        calls: put_lamp(room, lamp)
      <room> gets a lamp:
        means: It gets any lamp.
        calls: put_any_lamp(room)
  ````
- **AND** a vocabulary -> $W:
  ````
  entries: |
    kinds:
      lamp:
        means: Something that shines when it is switched on.
        calls: add_lamp()
      room:
        means: A place that has the lamps it got.
        calls: add_room()
    checks:
      <lamp> is ready:
        means: It can be switched on.
        calls: is_ready(lamp)
      <room> is ready:
        means: It has a lamp.
        calls: has_lamp(room)
  ````
- **AND** a vocabulary -> $X:
  ````
  entries: |
    checks:
      <str> is long:
        means: It has many letters.
        calls: is_long(str)
      <int> is long:
        means: It has many digits.
        calls: is_large(int)
  ````
- **AND** a vocabulary -> $Y:
  ````
  entries: |
    checks:
      <value> is long:
        means: It has many parts.
        calls: is_long(value)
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

### Requirement: A step can give its result a name
A step that gives a result SHALL be able to end in an arrow and a name, before the colon if a block follows. The result
then has that name too, and keeps it when the next one comes. On a step that gives none, the arrow is an unknown word.
On the page of its vocabulary, such an action has either `gives` or a `<new …>`. Only a thing can be new, and a check
gives nothing.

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
  text: |
    language: lists
    version: v0
    about: Putting things in order.
    actions:
      the labels are sorted:
        means: Gives them from A to Z.
        block: seq
        gives: seq
        calls: sort_labels(seq)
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
  entries: |
    kinds:
      lamp:
        means: Something that shines when it is switched on.
        calls: add_lamp()
    actions:
      the label of <lamp> is read as <new str>:
        means: Gives the text on it.
        calls: read_label(lamp, str)
  ````
- **AND** a vocabulary -> $W:
  ````
  entries: |
    kinds:
      lamp:
        means: Something that shines when it is switched on.
        calls: add_lamp()
      room:
        means: A place that has the lamps it got.
        calls: add_room()
    actions:
      <room> gets <new lamp>:
        means: The lamp is in the room from then on.
        gives: str
        calls: put_lamp(room, lamp)
  ````
- **AND** a vocabulary -> $X:
  ````
  entries: |
    kinds:
      lamp:
        means: Something that shines when it is switched on.
        calls: add_lamp()
    checks:
      <lamp> is bright:
        means: It has many watts.
        gives: int
        calls: is_bright(lamp)
  ````
- **THEN** $V isn't sound
- **AND** $W isn't sound
- **AND** $X isn't sound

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
  text: |
    language: boxes
    version: v0
    about: Things to put things in.
    kinds:
      box:
        means: Something to put things in.
        calls: add_box()
    checks:
      <box> [is | isn't] empty:
        means: Nothing is in it.
        calls: is_empty(box)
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

## ADDED Requirements

### Requirement: A page explains everything on it
Each value, kind, action and check SHALL have `means`, a text for people. A place in a sentence is `<name:type>`, and
`<lamp>` is shorthand for `<lamp:lamp>`. No two places of a sentence have the same name. The type is one of YAML's, a
kind, or one of the `values`, which are types of YAML's with a name and a meaning. What such a name means isn't checked.
What is unknown, missing or there twice on a page is a flaw, and a vocabulary with flaws isn't sound.

#### Scenario: A value under another name, and two things of one kind
- **GIVEN** a vocabulary -> $V:
  ````
  text: |
    language: dimmers
    version: v0
    about: Lamps that shine more or less.
    values:
      share:
        means: How much of the full light, from 0 to 1.
        type: number
    kinds:
      dimmer:
        means: A lamp that can be turned up and down.
        calls: add_dimmer()
    actions:
      <dimmer> is turned to <share>:
        means: It shines that much from then on.
        calls: turn(dimmer, share)
    checks:
      <dimmer> is brighter than <other:dimmer>:
        means: It is turned to a larger share.
        calls: is_brighter(dimmer, other)
  ````
- **AND** a specification -> $S:
  ````
  text: |
    Feature: dimmers
      Uses:
        dimmers v0

      Scenario: up and down
        Given a dimmer -> $A
        And a dimmer -> $B
        When $A is turned to 0.5
        And $A is turned to 40
        And $A is turned to "half"
        Then $A is brighter than $B
        And $A is brighter than 0.2
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at                      | word       | cause      |
  |-------------------------|------------|------------|
  | $A is turned to "half"  | "\"half\"" | wrong kind |
  | $A is brighter than 0.2 | "0.2"      | wrong kind |

#### Scenario: Pages with a flaw
- **WHEN** each page is read -> $flaws:
  | entries                                                                                                          |
  |------------------------------------------------------------------------------------------------------------------|
  | '{kinds: {lamp: {calls: add_lamp()}}}'                                                                           |
  | '{kinds: {lamp: {means: "", calls: add_lamp()}}}'                                                                |
  | '{kinds: {lamp: {means: It shines., colour: red}}}'                                                              |
  | '{kinds: {lamp: {means: It shines., fields: {watts: inte}}}}'                                                    |
  | '{values: {day: {means: A day., type: date}}}'                                                                   |
  | '{values: {lamp: {means: A name., type: str}}, kinds: {lamp: {means: It shines.}}}'                              |
  | '{checks: {<str> is above <str>: {means: It comes first., calls: "is_above(str, str)"}}}'                        |
  | '{checks: {<day> is over: {means: It is past., calls: is_over(day)}}}'                                           |
  | '{actions: {it rains: {means: Rain falls.}}}'                                                                    |
  | '{actions: {it rains: {means: Rain falls., calls: rain()}, it rains: {means: It pours., calls: pour()}}}'        |
  | '{actions: {it rains on <day>: {means: Rain falls., calls: rain()}}, values: {day: {means: A day., type: str}}}' |
  | '{checks: {<int> is large: {means: It is large., calls: is_larger(10)}}}'                                        |
  | 'lamps shine'                                                                                                    |
- **THEN** $flaws equals:
  | at                   | word   | flaw            |
  |----------------------|--------|-----------------|
  | lamp                 | means  | missing         |
  | lamp                 | means  | missing         |
  | lamp                 | colour | unknown key     |
  | lamp                 | inte   | unknown type    |
  | day                  | date   | unknown type    |
  | lamp                 | lamp   | taken name      |
  | <str> is above <str> | str    | taken name      |
  | <day> is over        | day    | unknown type    |
  | it rains             | calls  | missing         |
  |                      |        | unreadable page |
  | it rains on <day>    | day    | wrong arguments |
  | <int> is large       | "10"   | wrong arguments |
  |                      |        | unreadable page |

### Requirement: A page points at its code
Each action and check SHALL say with `calls` which function answers for it, and in which order that gets what stands in
the sentence. A kind says the same with `calls` for introducing a thing from its fields, where one that wasn't given is
null, and with `reads` for reading a field of a thing. Without one of them, a kind can't be introduced or read. The code
itself is named where the vocabulary is handed over. A function that is missing, unused or of another sort is a flaw.

#### Scenario: The page and the code don't agree
- **GIVEN** a vocabulary -> $V:
  ````
  functions: [add_lamp, lose]
  entries: |
    kinds:
      lamp:
        means: Something that shines when it is switched on.
        calls: add_lamp()
    actions:
      <lamp> is switched on:
        means: It is lit from then on.
        calls: switch_on(lamp)
  ````
- **THEN** $V isn't sound
- **AND** $V.flaws equals:
  | at                    | word      | flaw             |
  |-----------------------|-----------|------------------|
  | <lamp> is switched on | switch_on | missing function |
  |                       | lose      | unused function  |

#### Scenario: A kind that can't be introduced, and one that can't be read
- **GIVEN** a vocabulary -> $V:
  ````
  text: |
    language: signals
    version: v0
    about: Lamps that say something.
    kinds:
      lamp:
        means: Something that shines when it is switched on.
        fields: {watts: int}
        calls: add_lamp(watts)
      signal:
        means: What a lamp says by blinking.
        fields: {colour: str}
        reads: read_signal(signal, field)
    actions:
      <lamp> blinks:
        means: Gives what it says.
        gives: signal
        calls: blink(lamp)
  ````
- **AND** a specification -> $S:
  ````
  text: |
    Feature: signals
      Uses:
        data v0
        signals v0

      Scenario: one signal
        Given a lamp with {watts: 40} -> $A
        And a signal
        When $A blinks -> $s
        Then $s.colour equals "red"
        And $A.watts equals 40
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at                 | word     | cause        |
  |--------------------|----------|--------------|
  | a signal           | signal   | unknown word |
  | $A.watts equals 40 | $A.watts | wrong kind   |
