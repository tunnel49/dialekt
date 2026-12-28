## MODIFIED Requirements

### Requirement: A domain brings a vocabulary
A domain SHALL bring a vocabulary as a page in YAML: `language`, `version`, `about`, `values`, `kinds`, `actions` and
`checks`. A kind has `fields`, its properties. An action or a check is a sentence. In it, `<lamp>` points at a thing,
`<new lamp>` introduces one, and `[is | isn't]` holds a wording and its opposite. `takes` says what stands under the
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
      takes: other:value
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
      takes: seq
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
