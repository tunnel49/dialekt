# dialekt Specification

## Purpose

Says how dialekt, the language for specifications that run, reads a specification, what a step in it means, and when a
scenario passes. Its scenarios are written in dialekt, and dialekt runs them.

The specifications inside the scenarios are about lamps, only because something has to be specified there. A lamp is
lit once it has been switched on, and a room has the lamps that it got. A lamp that got lost can't be read or switched
on. Where only the scenarios of such a specification are written out, it uses `data v0`, `lamps v0` and `rooms v0`.

A vocabulary in them has the text of a page. Where only the entries are written out, the page also has a language, a
version and what it is about. Where the functions aren't listed, the code has each one that the page calls.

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
- unknown vocabulary: there is none with that name, or not in that version, or no page that can be used at that path, or
  a step begins with a name that the list doesn't give. The word is the name, the version or the path.
- unknown kind: a vocabulary on the list uses a kind that none of those it can use brings. The word is the kind.
- clash: the vocabularies on the list can't be used together.

A specification that is run has results, one for each scenario: "passes", "isn't so" for a check that failed, or what
kept a step from being answered or done, and at which step.

Uses:
  /dialekt/dsl/data.yaml
  /dialekt/dsl/dialekt.yaml

## Requirements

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
    - name: root
      means: The folder where paths begin, or the reason why there is none.
      fields: {path: str, reason: str}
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
    - name: folder
      means: Files and links by their paths, in a folder of their own.
      fields: {files: map(any), links: map(any), root: str}
      calls: add_folder(files, links, root)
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
    - sentence: <specification> is read in <folder>
      means: It is read, and paths begin at the root of the folder, or at the folder itself if it has none.
      calls: check_in(specification, folder)
    - sentence: <specification> is run in <folder>
      means: It is run, and paths begin in the same place.
      calls: run_in(specification, folder)
    - sentence: the root is looked for from <str> in <folder>
      gives: root
      means: Nobody has given a root, and dialekt starts at this path.
      calls: find_root(str, folder)
    - sentence: the root <given:str> is given at <str> in <folder>
      gives: root
      means: Somebody has given that root, and dialekt starts at this path.
      calls: give_root(given, str, folder)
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

### Requirement: A specification names its vocabularies
A specification SHALL list the vocabularies that its sentences come from, under a line `Uses:` above its first scenario:
on each line a name and a version, or the path of a page. The list stands once and ends at a blank line. Two
vocabularies on the list clash when they bring the same kind or could claim the same sentence, whether the specification
uses it or not. A vocabulary can use a kind that another one on the list brings. A mistake in the list is told before
any step is read.

#### Scenario: Two vocabularies in one specification
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a vocabulary: -> $V
  ````
  text: |
    language: torches
    version: v0
    about: Lights to carry.
    kinds:
      - name: torch
        means: A light to carry.
        calls: add_torch()
    actions:
      - sentence: <torch> is switched on
        means: It is lit from then on.
        calls: switch_on(torch)
  ````
- **AND** a specification: -> $S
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
- **AND** a specification: -> $T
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a vocabulary: -> $V
  ````
  text: |
    language: offices
    version: v0
    about: Places to work in.
    values:
      - name: is
        means: Whether it is so.
        choice: {is: true, isn't: false}
    kinds:
      - name: office
        means: A place to work in.
        fields: {floor: int, label: str}
        calls: add_office(floor, label)
        reads: read_office(office, field)
    checks:
      - sentence: <office> <is> open
        means: Somebody can go in.
        calls: check_open(office, is)
  ````
- **AND** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
      And a lamp: -> $D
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
  | "a lamp: -> $D"                   |        | wrong kind |
  | $t isn't lit                      | $t     | wrong kind |
  | $A.watts equals "40"              | "40"   | wrong kind |
  | $A.watts doesn't equal "40"       | "40"   | wrong kind |
  | $A.watts equals $A.label          | $A.label | wrong kind |
  | "$A.label equals:"                |        | wrong kind |

#### Scenario: Whole numbers and decimals
- **GIVEN** a specification: -> $S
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

### Requirement: A table under a step is a list
Rows between `|` directly under a step SHALL be read as the YAML list that they stand for, and that list is the last
value of the step. The first row has the names, and every other row is a mapping. An empty cell is YAML's null. A
comment in a cell is refused, since YAML would drop it. A line of dashes under the names is allowed and adds nothing.

#### Scenario: The list that a table stands for
- **GIVEN** a specification: -> $S
  ````
  scenarios: |
    Scenario: with a line of dashes
      Given a lamp: -> $A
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a vocabulary: -> $V
  ````
  entries: |
    kinds:
      - name: lamp
        means: Something that shines when it is switched on.
        fields: {watts: int}
        calls: add_lamp(watts)
        reads: read_lamp(lamp, field)
      - name: room
        means: A place that has the lamps it got.
        calls: add_room()
    actions:
      - sentence: <room> gets <new lamp>
        means: The lamp is in the room from then on.
        calls: put_lamp(room, lamp)
      - sentence: <room> gets a lamp
        means: It gets any lamp.
        calls: put_any_lamp(room)
  ````
- **AND** a vocabulary: -> $W
  ````
  entries: |
    kinds:
      - name: lamp
        means: Something that shines when it is switched on.
        calls: add_lamp()
      - name: room
        means: A place that has the lamps it got.
        calls: add_room()
    checks:
      - sentence: <lamp> is ready
        means: It can be switched on.
        calls: is_ready(lamp)
      - sentence: <room> is ready
        means: It has a lamp.
        calls: has_lamp(room)
  ````
- **AND** a vocabulary: -> $X
  ````
  entries: |
    checks:
      - sentence: <str> is long
        means: It has many letters.
        calls: is_long(str)
      - sentence: <int> is long
        means: It has many digits.
        calls: is_large(int)
  ````
- **AND** a vocabulary: -> $Y
  ````
  entries: |
    checks:
      - sentence: <value> is long
        means: It has many parts.
        calls: is_long(value)
  ````
- **THEN** $V isn't sound
- **AND** $W isn't sound
- **AND** $X isn't sound
- **AND** $Y is sound

#### Scenario: Words that don't fit
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
  ````
  scenarios: |
    Background:
      Given a lamp with {watts: 40, label: by the window} -> $A

    Scenario: a block
      Given a lamp: -> $B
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
      And a lamp: -> $C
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
A step that gives a result SHALL be able to end in an arrow and a name, after the colon if a block follows. The result
then has that name too, and keeps it when the next one comes. On a step that gives none, the arrow is an unknown word.
On the page of its vocabulary, such an action has either `gives` or a `<new …>`. Only a thing can be new, and a check
gives nothing.

#### Scenario: A name that lasts
- **GIVEN** a specification: -> $S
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

#### Scenario: The name stands after the colon
- **GIVEN** a vocabulary: -> $V
  ````
  text: |
    language: lists
    version: v0
    about: Putting things in order.
    actions:
      - sentence: the labels are sorted
        takes: labels:seq(any)
        gives: seq(any)
        means: Gives them from A to Z.
        calls: sort_labels(labels)
  ````
- **AND** a specification: -> $S
  ````
  text: |
    Feature: labels
      Uses:
        data v0
        lists v0

      Scenario: sorted
        When the labels are sorted: -> $sorted
          | label |
          | Shelf |
          | Desk  |
        Then $sorted equals $result
  ````
- **WHEN** $S is read
- **THEN** $S isn't refused

#### Scenario: The name stands before the colon
- **GIVEN** a specification: -> $S
  ````
  scenarios: |
    Scenario: the colon isn't the end of the sentence
      Given a lamp -> $A:
        ```
        label: Desk
        ```
      Then $A isn't lit
  ````
- **WHEN** $S is read
- **THEN** $S.mistakes equals:
  | at              | word | cause            |
  |-----------------|------|------------------|
  | "a lamp -> $A:" |      | unreadable block |

#### Scenario: Nothing to name, or a name that can't be given
- **GIVEN** a specification: -> $S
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
- **GIVEN** a vocabulary: -> $V
  ````
  entries: |
    kinds:
      - name: lamp
        means: Something that shines when it is switched on.
        calls: add_lamp()
    actions:
      - sentence: the label of <lamp> is read as <new str>
        means: Gives the text on it.
        calls: read_label(lamp, str)
  ````
- **AND** a vocabulary: -> $W
  ````
  entries: |
    kinds:
      - name: lamp
        means: Something that shines when it is switched on.
        calls: add_lamp()
      - name: room
        means: A place that has the lamps it got.
        calls: add_room()
    actions:
      - sentence: <room> gets <new lamp>
        gives: str
        means: The lamp is in the room from then on.
        calls: put_lamp(room, lamp)
  ````
- **AND** a vocabulary: -> $X
  ````
  entries: |
    kinds:
      - name: lamp
        means: Something that shines when it is switched on.
        calls: add_lamp()
    checks:
      - sentence: <lamp> is bright
        gives: int
        means: It has many watts.
        calls: is_bright(lamp)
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a specification: -> $S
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
- **GIVEN** a vocabulary: -> $V
  ````
  entries: |
    kinds:
      - name: lamp
        means: Something that shines when it is switched on.
        fields: {max watts: int}
        calls: add_lamp(max watts)
        reads: read_lamp(lamp, field)
  ````
- **AND** a vocabulary: -> $W
  ````
  entries: |
    kinds:
      - name: lamp
        means: Something that shines when it is switched on.
        fields: {max-watts: int}
        calls: add_lamp(max-watts)
        reads: read_lamp(lamp, field)
  ````
- **AND** a vocabulary: -> $X
  ````
  entries: |
    kinds:
      - name: lamp
        means: Something that shines when it is switched on.
        fields: {max_watts: int}
        calls: add_lamp(max_watts)
        reads: read_lamp(lamp, field)
  ````
- **THEN** $V isn't sound
- **AND** $W isn't sound
- **AND** $X is sound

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

### Requirement: A page explains everything on it
Each value, kind, action and check SHALL have `means`, a text for people. A place in a sentence is `<name:type>`, and
`<lamp>` is shorthand for `<lamp:lamp>`. No two places of a sentence have the same name. The type is one of YAML's, a
kind, or one of the `values`, which are types of YAML's with a name and a meaning. What such a name means isn't checked.
What is unknown, missing or there twice on a page is a flaw, and a vocabulary with flaws isn't sound.

#### Scenario: A value under another name, and two things of one kind
- **GIVEN** a vocabulary: -> $V
  ````
  text: |
    language: dimmers
    version: v0
    about: Lamps that shine more or less.
    values:
      - name: share
        means: How much of the full light, from 0 to 1.
        type: number
    kinds:
      - name: dimmer
        means: A lamp that can be turned up and down.
        calls: add_dimmer()
    actions:
      - sentence: <dimmer> is turned to <share>
        means: It shines that much from then on.
        calls: turn(dimmer, share)
    checks:
      - sentence: <dimmer> is brighter than <other:dimmer>
        means: It is turned to a larger share.
        calls: is_brighter(dimmer, other)
  ````
- **AND** a specification: -> $S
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
  | at                      | word  | cause        |
  |-------------------------|-------|--------------|
  | $A is turned to "half"  | half  | wrong kind   |
  | $A is brighter than 0.2 | "0.2" | unknown word |

#### Scenario: Pages with a flaw
- **WHEN** each page is read: -> $flaws
  | entries                                                                                                                          |
  |----------------------------------------------------------------------------------------------------------------------------------|
  | '{kinds: [{name: lamp, calls: add_lamp()}]}'                                                                                     |
  | '{kinds: [{name: lamp, means: "", calls: add_lamp()}]}'                                                                          |
  | '{kinds: [{name: lamp, means: It shines., colour: red}]}'                                                                        |
  | '{kinds: [{name: lamp, means: It shines., fields: {watts: inte}}]}'                                                              |
  | '{values: [{name: day, means: A day., type: date}]}'                                                                             |
  | '{values: [{name: lamp, means: A name., type: str}], kinds: [{name: lamp, means: It shines.}]}'                                  |
  | '{checks: [{sentence: <str> is above <str>, means: It comes first., calls: "is_above(str, str)"}]}'                              |
  | '{checks: [{sentence: <day> is over, means: It is past., calls: is_over(day)}]}'                                                 |
  | '{actions: [{sentence: it rains, means: Rain falls.}]}'                                                                          |
  | '{actions: [{sentence: it rains, means: Rain falls., calls: rain()}, {sentence: it rains, means: It pours., calls: pour()}]}'    |
  | '{actions: [{sentence: it rains on <day>, means: Rain falls., calls: rain()}], values: [{name: day, means: A day., type: str}]}' |
  | '{checks: [{sentence: <int> is large, means: It is large., calls: is_larger(10)}]}'                                              |
  | 'lamps shine'                                                                                                                    |
- **THEN** $flaws equals:
  | at                   | word     | flaw            |
  |----------------------|----------|-----------------|
  | lamp                 | means    | missing         |
  | lamp                 | means    | missing         |
  | lamp                 | colour   | unknown key     |
  | lamp                 | inte     | unknown type    |
  | day                  | date     | unknown type    |
  | lamp                 | lamp     | taken name      |
  | <str> is above <str> | str      | taken name      |
  | <day> is over        | day      | unknown type    |
  | it rains             | calls    | missing         |
  | it rains             | it rains | taken name      |
  | it rains on <day>    | day      | wrong arguments |
  | <int> is large       | "10"     | wrong arguments |
  |                      |          | unreadable page |

### Requirement: A page points at its code
Each action and check SHALL say with `calls` which function answers for it, and in which order that gets what stands in
the sentence. A kind says the same with `calls` for introducing a thing from its fields, where one that wasn't given is
null, and with `reads` for reading a field of a thing. Without one of them, a kind can't be introduced or read. The code
itself is named where the vocabulary is handed over. A function that is missing, unused or of another sort is a flaw.

#### Scenario: The page and the code don't agree
- **GIVEN** a vocabulary: -> $V
  ````
  functions: [add_lamp, lose]
  entries: |
    kinds:
      - name: lamp
        means: Something that shines when it is switched on.
        calls: add_lamp()
    actions:
      - sentence: <lamp> is switched on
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
- **GIVEN** a vocabulary: -> $V
  ````
  text: |
    language: signals
    version: v0
    about: Lamps that say something.
    kinds:
      - name: lamp
        means: Something that shines when it is switched on.
        fields: {watts: int}
        calls: add_lamp(watts)
      - name: signal
        means: What a lamp says by blinking.
        fields: {colour: str}
        reads: read_signal(signal, field)
    actions:
      - sentence: <lamp> blinks
        gives: signal
        means: Gives what it says.
        calls: blink(lamp)
  ````
- **AND** a specification: -> $S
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

### Requirement: A page in the same repository is named by its path
A line under `Uses:` SHALL also be able to name a page by its path from the root of the repository, such as
`/words/torches.yaml`, with or without `as`. dialekt opens that file. The code behind it is handed over without a page,
under the page's `language`, and with its `version` if it has one, which such a page doesn't need. A path that begins
elsewhere or leads out of the root is refused. A name and a version still mean a vocabulary that is handed over with its
page, as `data v0` is.

#### Scenario: A file in the repository, also under another name
- **GIVEN** a folder: -> $F
  ````
  files:
    words/torches.yaml: |
      language: torches
      about: Lights to carry.
      values:
        - name: burns
          means: Whether it burns.
          choice: {burns: true, doesn't burn: false}
      kinds:
        - name: torch
          means: A light to carry.
          calls: add_torch()
      actions:
        - sentence: <torch> is lit up
          means: It burns from then on.
          calls: light(torch)
      checks:
        - sentence: <torch> <burns>
          means: It has been lit up.
          calls: check_burning(torch, burns)
  ````
- **AND** a specification: -> $S
  ````
  text: |
    Feature: torches
      Uses:
        lamps v0
        /words/torches.yaml

      Scenario: beside a lamp
        Given a torch -> $T
        And a lamp -> $A
        When $T is lit up
        Then $T burns
        And $A isn't lit
  ````
- **AND** a specification: -> $N
  ````
  text: |
    Feature: torches
      Uses:
        /words/torches.yaml as cellar

      Scenario: in the cellar
        Given on cellar: a torch -> $T
        Then on cellar: $T doesn't burn
  ````
- **WHEN** $S is run in $F
- **AND** $N is run in $F
- **THEN** $S passes
- **AND** $N passes

#### Scenario: Lines that lead to no page
- **GIVEN** a folder: -> $F
  ````
  files:
    root/words/torches.yaml: |
      language: torches
      about: Lights to carry.
    root/words/notes.yaml: |
      about: Lights to carry.
    root/words/candles.yaml: |
      language: candles
      about: Lights to put on a table.
    elsewhere.yaml: |
      language: elsewhere
      about: Lights in another repository.
  links:
    root/words/elsewhere.yaml: ../../elsewhere.yaml
  root: root
  ````
- **AND** a specification: -> $S
  ````
  text: |
    Feature: torches
      Uses:
        /words/torch.yaml
        /words/notes.yaml
        /words/candles.yaml
        /words/elsewhere.yaml
        ./words/torches.yaml
        words/torches.yaml
        /words/../../elsewhere.yaml
        /words/torches.yaml v0
        torches v0
        data

      Scenario: nothing
        Then 1 equals 1
  ````
- **WHEN** $S is run in $F
- **THEN** $S.mistakes equals:
  | at                          | word                  | cause              |
  |-----------------------------|-----------------------|--------------------|
  | /words/torch.yaml           | /words/torch.yaml     | unknown vocabulary |
  | /words/notes.yaml           | /words/notes.yaml     | unknown vocabulary |
  | /words/candles.yaml         | /words/candles.yaml   | unknown vocabulary |
  | /words/elsewhere.yaml       | /words/elsewhere.yaml | unknown vocabulary |
  | ./words/torches.yaml        |                       | stray line         |
  | words/torches.yaml          |                       | stray line         |
  | /words/../../elsewhere.yaml |                       | stray line         |
  | /words/torches.yaml v0      |                       | stray line         |
  | torches v0                  | torches               | unknown vocabulary |
  | data                        |                       | stray line         |

#### Scenario: Two pages with the same name
- **GIVEN** a folder: -> $F
  ````
  files:
    here/torches.yaml: |
      language: torches
      about: Lights to carry.
    there/torches.yaml: |
      language: torches
      about: Lights to throw.
  ````
- **AND** a specification: -> $S
  ````
  text: |
    Feature: torches
      Uses:
        /here/torches.yaml
        /there/torches.yaml
        /there/torches.yaml as thrown

      Scenario: nothing
        Then 1 equals 1
  ````
- **WHEN** $S is read in $F
- **THEN** $S.mistakes equals:
  | at                            | word    | cause      |
  |-------------------------------|---------|------------|
  | /there/torches.yaml           | torches | taken name |
  | /there/torches.yaml as thrown |         | clash      |

### Requirement: The root is given, or it is the git root
Paths SHALL begin at the root that dialekt is given. Without one, they begin at the git root of the folder where dialekt
starts: the nearest folder up from there with a `.git` in it, which is a file in a worktree. If there is no such folder
either, a path on the list is refused, and the reason says that a `root-path` can be given. A specification without a
path needs no root.

#### Scenario: Where paths begin
- **GIVEN** a folder: -> $F
  ````
  files:
    work/.git/HEAD: "ref: refs/heads/main"
    work/lend/src/main.rs: ""
    work/copy/.git: "gitdir: ../.git/worktrees/copy"
    work/copy/lend/main.rs: ""
    elsewhere/notes: ""
  ````
- **WHEN** the root is looked for from "work/lend/src" in $F -> $above
- **AND** the root is looked for from "work" in $F -> $here
- **AND** the root is looked for from "work/copy/lend" in $F -> $worktree
- **AND** the root "work/lend" is given at "work/lend/src" in $F -> $given
- **AND** the root is looked for from "elsewhere" in $F -> $nowhere
- **THEN** $above equals:
  ```
  {path: work}
  ```
- **AND** $here equals $above
- **AND** $worktree.path equals "work/copy"
- **AND** $given.path equals "work/lend"
- **AND** $nowhere.reason equals "there is no git root here, so give a root-path"
