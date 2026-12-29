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

## ADDED Requirements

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
