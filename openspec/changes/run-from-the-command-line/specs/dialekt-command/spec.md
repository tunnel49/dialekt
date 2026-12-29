## Purpose
Says how `dialekt` is run from the command line: what it is given, what it prints, and when it says that all is well. The
scenarios are written in dialekt.

It is run in a folder with files. Each folder in these scenarios also has a folder `words`, with the vocabularies
`lamps v0` and `rooms v0` of dialekt's own specification in `lamps.yaml` and `rooms.yaml`, and a file `testbed`, a
shell script that answers for them. A lamp is lit once it has been switched on, and a lamp that got lost can't be asked.

A run has an exit status, an output, and errors, which are what it writes to standard error. The end of the last
line isn't part of either.

Uses:
  data v0
  commands v0

## ADDED Requirements

### Requirement: The vocabulary of commands
The scenarios of this specification SHALL use one vocabulary beside the one for data. "Is run" runs `dialekt` with
these arguments, as a shell would divide them.

#### Scenario: The vocabulary that these scenarios are written in
- **WHEN** the vocabulary "commands v0" is read -> $v
- **THEN** $v equals:
  ````
  language: commands
  version: v0
  about: Running dialekt from the command line.
  kinds:
    - name: folder
      means: Some files, in a folder of their own.
      fields: {files: map(any)}
      calls: add_folder(files)
      reads: read_folder(folder, field)
    - name: run
      means: What came of running dialekt once.
      fields: {status: int, output: str, errors: str}
      reads: read_run(run, field)
  actions:
    - sentence: the vocabulary <str> is read
      gives: map(any)
      means: Gives its page.
      calls: read_page(str)
    - sentence: in <folder> dialekt is run with <str>
      gives: run
      means: Its arguments are divided as a shell would do it.
      calls: run_dialekt(folder, str)
  ````

### Requirement: Specifications are run with a testbed
`dialekt` SHALL be given the files of one or more specifications, then a folder of vocabularies and, after `--`, the
command that starts the testbed. It runs every scenario of every specification with it. Each file in the folder is the
page of a vocabulary. The status is 0 only if every scenario passes, and the last
line of the output says how many do.

#### Scenario: Every scenario passes
- **GIVEN** a folder: -> $F
  ````
  files:
    lamps.feature: |
      Feature: lamps
        Uses:
          lamps v0

        Scenario: lit
          Given a lamp -> $A
          When $A is switched on
          Then $A is lit

        Scenario: dark
          Given a lamp -> $A
          Then $A isn't lit
    specs/rooms.feature: |
      Feature: rooms
        Uses:
          lamps v0
          rooms v0

        Scenario: empty
          Given a room -> $R
          Then $R doesn't have a lamp
  ````
- **WHEN** in $F dialekt is run with "lamps.feature specs/rooms.feature --vocabularies words -- sh testbed" -> $r
- **THEN** $r.status equals 0
- **AND** $r.output equals "3 of 3 scenarios pass"
- **AND** $r.errors equals ""

#### Scenario: A specification that needs no testbed
- **GIVEN** a folder: -> $F
  ````
  files:
    sums.feature: |
      Feature: sums
        Uses:
          data v0

        Scenario: one
          Then 1 equals 1.0
  ````
- **WHEN** in $F dialekt is run with "sums.feature" -> $r
- **THEN** $r.status equals 0
- **AND** $r.output equals "1 of 1 scenarios pass"

### Requirement: What stopped a scenario is shown
For each scenario that doesn't pass, the output SHALL have the file and the line of the step that stopped it, the
scenario, the step and the reason, with the values in the step if it wasn't so. The other scenarios still run, and the
status is 1.

#### Scenario: Two of three are stopped
- **GIVEN** a folder: -> $F
  ````
  files:
    lamps.feature: |
      Feature: lamps
        Uses:
          data v0
          lamps v0

        Scenario: moved
          Given a lamp with {label: Desk} -> $A
          Then $A.label equals "Sofa"

        Scenario: lost
          Given a lamp -> $A
          When $A gets lost
          Then $A isn't lit

        Scenario: dark
          Given a lamp -> $A
          Then $A isn't lit
  ````
- **WHEN** in $F dialekt is run with "lamps.feature --vocabularies words -- sh testbed" -> $r
- **THEN** $r.status equals 1
- **AND** $r.output equals:
  ````
  |
    lamps.feature:8: moved: $A.label equals "Sofa": isn't so
      $A.label: Desk
    lamps.feature:13: lost: $A isn't lit: couldn't be answered: the lamp is lost
    1 of 3 scenarios pass
  ````
- **AND** $r.errors equals ""

### Requirement: Nothing runs until everything can
All specifications SHALL be read before the testbed is started, and before any scenario runs. If one of them can't be
read or has a mistake, or if the testbed doesn't have exactly the functions that the pages call, nothing runs. The status is then 2,
the errors have every reason, and there is no output.

#### Scenario: Mistakes in two specifications
- **GIVEN** a folder: -> $F
  ````
  files:
    dark.feature: |
      Feature: dark
        Uses:
          lamps v0

        Scenario: dark
          Given a lamp -> $A
          Then $A isn't lit
    lit.feature: |
      Feature: lit
        Uses:
          lamps v0

        Scenario: lit
          Given a lamp -> $A
          Then $A is litt
          And $B is lit
    old.feature: |
      Feature: old
        Uses:
          lamps v9

        Scenario: old
          Then 1 equals 1
  ````
- **WHEN** in $F dialekt is run with "dark.feature lit.feature old.feature --vocabularies words -- sh testbed" -> $r
- **THEN** $r.status equals 2
- **AND** $r.output equals ""
- **AND** $r.errors equals:
  ````
  |
    lit.feature:7: $A is litt: unknown word: after "$A is" expected lit or switched
    lit.feature:8: $B is lit: unknown name: nobody gave the name $B
    old.feature:3: lamps v9: unknown vocabulary: there is no vocabulary lamps v9
  ````

#### Scenario: A testbed with other words
- **GIVEN** a folder: -> $F
  ````
  files:
    words/doors.yaml: |
      language: doors
      version: v0
      about: Doors that open.
      kinds:
        - name: door
          means: Something to go through.
          calls: add_door()
    sums.feature: |
      Feature: sums
        Uses:
          data v0

        Scenario: one
          Then 1 equals 1
  ````
- **WHEN** in $F dialekt is run with "sums.feature --vocabularies words -- sh testbed" -> $r
- **THEN** $r.status equals 2
- **AND** $r.output equals ""
- **AND** $r.errors equals:
  ````
  |
    the testbed has other functions than the pages call
      doors v0: only in the page: add_door
  ````

### Requirement: A testbed is a program that says where it is
The first line that a testbed prints SHALL be its address, such as `127.0.0.1:8080`, and whatever it prints later is
shown among the errors. It ends when its standard input ends, which is after the last scenario, or when `dialekt` itself
has ended. If it ends before it gave an address, nothing runs. If it ends badly later, the status is 1 even when every
scenario passes.

#### Scenario: Testbeds that don't start
- **GIVEN** a folder: -> $F
  ````
  files:
    sums.feature: |
      Feature: sums
        Uses:
          data v0

        Scenario: one
          Then 1 equals 1
    broken: |
      exit 3
  ````
- **WHEN** in $F dialekt is run with "sums.feature --vocabularies words -- sh broken" -> $broken
- **AND** in $F dialekt is run with "sums.feature --vocabularies words -- ./nothing" -> $nothing
- **THEN** $broken.status equals 2
- **AND** $broken.output equals ""
- **AND** $broken.errors equals "the testbed ended before it gave its address: exit status: 3"
- **AND** $nothing.status equals 2
- **AND** $nothing.errors equals "the testbed doesn't start: ./nothing: No such file or directory (os error 2)"

#### Scenario: A testbed that ends badly
- **GIVEN** a folder: -> $F
  ````
  files:
    dark.feature: |
      Feature: dark
        Uses:
          lamps v0

        Scenario: dark
          Given a lamp -> $A
          Then $A isn't lit
    leaky: |
      sh testbed
      exit 3
  ````
- **WHEN** in $F dialekt is run with "dark.feature --vocabularies words -- sh leaky" -> $r
- **THEN** $r.status equals 1
- **AND** $r.output equals "1 of 1 scenarios pass"
- **AND** $r.errors equals "the testbed didn't end well: exit status: 3"

### Requirement: A command that can't be understood says how to write it
Without a specification, with a word that begins with a dash and isn't known, or with only one of the vocabularies and
the testbed, nothing SHALL run. The status is 2 and the errors show how the command is written.

#### Scenario: Commands that aren't
- **GIVEN** a folder -> $F
- **WHEN** in $F dialekt is run with "" -> $empty
- **AND** in $F dialekt is run with "a.feature --fast" -> $unknown
- **AND** in $F dialekt is run with "a.feature --vocabularies words" -> $half
- **THEN** $empty.status equals 2
- **AND** $unknown.status equals 2
- **AND** $half.status equals 2
- **AND** $empty.errors equals:
  ````
  |
    usage: dialekt <specification>...
           dialekt <specification>... --vocabularies <folder> -- <testbed> [<argument>...]
  ````
- **AND** $unknown.errors equals $empty.errors
- **AND** $half.errors equals $empty.errors
