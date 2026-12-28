## MODIFIED Requirements

### Requirement: A domain brings a vocabulary
A domain SHALL bring a vocabulary as a page in YAML: `language`, `version`, `about`, and lists of `values`, `kinds`,
`actions` and `checks`. A value or a kind has a `name`, and a kind has `fields`. An action or a check has a `sentence`.
In it, `<lamp>` points at a thing, `<new lamp>` introduces one, and `[is | isn't]` holds a wording and its opposite.
`takes` says what stands under the step, and `gives` what an action gives. A kind that is brought twice, or used and not
brought, is refused.

#### Scenario: The vocabularies that the examples use
- **WHEN** the vocabulary "lamps v0" is read -> $l
- **THEN** $l equals:
  ````
  language: lamps
  version: v0
  about: Lamps that can be switched on.
  kinds:
    - name: lamp
      means: Something that shines when it is switched on.
      fields: {watts: number, label: str, timer: seq}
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
    - sentence: <lamp> [is | isn't] lit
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
    - sentence: <room> [has | doesn't have] <new lamp>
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
    - name: lamp
      means: Something that shines when it is switched on.
      fields: {colour: str, spot: map}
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
    - sentence: <lamp> [is | isn't] lit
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
    - sentence: <one:value> [equals | doesn't equal] <other:value>
      means: Both are the same, piece by piece.
      calls: equals(one, other)
    - sentence: <one:value> [equals | doesn't equal]
      takes: other:value
      means: Both are the same, piece by piece.
      calls: equals(one, other)
    - sentence: <seq> [is | isn't] empty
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
    - name: vocabulary
      means: A page in YAML, with the code behind it.
      fields: {text: str, entries: str, functions: seq, flaws: seq}
      calls: add_vocabulary(text, entries, functions, flaws)
      reads: read_vocabulary(vocabulary, field)
    - name: specification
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
    - sentence: the vocabulary <str> is read
      gives: map
      means: Gives its page.
      calls: read_page(str)
    - sentence: each page is read
      takes: seq
      gives: seq
      means: Gives the first flaw of each.
      calls: read_pages(seq)
    - sentence: <specification> is read
      means: Its mistakes are found, and nothing runs.
      calls: check(specification)
    - sentence: <specification> is run
      means: Its scenarios run, if there is no mistake in it.
      calls: run(specification)
  checks:
    - sentence: <vocabulary> [is | isn't] sound
      means: dialekt can use it.
      calls: is_sound(vocabulary)
    - sentence: <specification> [is | isn't] refused
      means: It has a mistake.
      calls: is_refused(specification)
    - sentence: <specification> [passes | doesn't pass]
      means: All its scenarios pass.
      calls: passes(specification)
    - sentence: <specification> runs <int> steps
      means: So many steps were run in all.
      calls: runs_steps(specification, int)
  ````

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
  | at                      | word  | cause        |
  |-------------------------|-------|--------------|
  | $A is turned to "half"  | half  | wrong kind   |
  | $A is brighter than 0.2 | "0.2" | unknown word |

#### Scenario: Pages with a flaw
- **WHEN** each page is read -> $flaws:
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
