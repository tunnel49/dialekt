## Purpose
Says how `dialekt` is run from the command line: what it is given, what it prints, and when it says that all is well.
The scenarios are written in dialekt.

It is run in a folder with files. Each folder in these scenarios is also a git root. In its folder `words` are the pages
`lamps.yaml` and `rooms.yaml` that the examples in dialekt's own specification use, and its file `testbed` is a shell
script that answers for them. A lamp is lit once it has been switched on, and a lamp that got lost can't be asked.

A run has an exit status, an output, and errors, which are what it writes to standard error. The end of the last
line isn't part of either.

Uses:
  /languages/data.yaml
  /specs/commands/commands.yaml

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
  values:
    - name: run
      means: What came of running dialekt once.
      fields: {status: int, output: str, errors: str}
  kinds:
    - name: folder
      means: Some files, in a folder of their own.
      fields: {files: map(any)}
      calls: add_folder(files)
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
`dialekt run` SHALL be given the files of one or more specifications and, after `--`, the command that starts the
testbed. It runs every scenario of every specification. The testbed answers for each page that they name by its path,
and dialekt itself for `data`. The status is 0 only if every scenario passes, and the last line of the output says how
many do.

#### Scenario: Every scenario passes
- **GIVEN** a folder: -> $F
  ````
  files:
    lamps.feature: |
      Feature: lamps
        Uses:
          /words/lamps.yaml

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
          /words/lamps.yaml
          /words/rooms.yaml

        Scenario: empty
          Given a room -> $R
          Then $R doesn't have a lamp
  ````
- **WHEN** in $F dialekt is run with "run lamps.feature specs/rooms.feature -- sh testbed" -> $r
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
- **WHEN** in $F dialekt is run with "run sums.feature" -> $r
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
          /words/lamps.yaml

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
- **WHEN** in $F dialekt is run with "run lamps.feature -- sh testbed" -> $r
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
All specifications SHALL be read before the testbed is started, and before any scenario runs. Nothing runs if one of
them can't be read or has a mistake, if a page needs a testbed and none is given, or if the testbed doesn't have exactly
the functions that the pages call. The status is then 2, the errors have every reason, and there is no output.

#### Scenario: Mistakes in two specifications
- **GIVEN** a folder: -> $F
  ````
  files:
    dark.feature: |
      Feature: dark
        Uses:
          /words/lamps.yaml

        Scenario: dark
          Given a lamp -> $A
          Then $A isn't lit
    lit.feature: |
      Feature: lit
        Uses:
          /words/lamps.yaml

        Scenario: lit
          Given a lamp -> $A
          Then $A is litt
          And $B is lit
    old.feature: |
      Feature: old
        Uses:
          /lamp.yaml

        Scenario: old
          Then 1 equals 1
  ````
- **WHEN** in $F dialekt is run with "run dark.feature lit.feature old.feature -- sh testbed" -> $r
- **THEN** $r.status equals 2
- **AND** $r.output equals ""
- **AND** $r.errors equals:
  ````
  |
    lit.feature:7: $A is litt: unknown word: after "$A is" expected lit or switched
    lit.feature:8: $B is lit: unknown name: nobody gave the name $B
    old.feature:3: /lamp.yaml: unknown vocabulary: /lamp.yaml can't be read: No such file or directory (os error 2)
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
      checks:
        - sentence: <door> is open
          means: Somebody can go through it.
          calls: check_open(door)
    doors.feature: |
      Feature: doors
        Uses:
          /words/doors.yaml

        Scenario: made
          Given a door -> $D
          Then $D is open
  ````
- **WHEN** in $F dialekt is run with "run doors.feature -- sh testbed" -> $r
- **THEN** $r.status equals 2
- **AND** $r.output equals ""
- **AND** $r.errors equals:
  ````
  |
    the testbed has other functions than the pages call
      doors v0: only in the page: add_door
      doors v0: only in the page: check_open
  ````

#### Scenario: Nobody to answer for a page
- **GIVEN** a folder: -> $F
  ````
  files:
    lamps.feature: |
      Feature: lamps
        Uses:
          /words/lamps.yaml

        Scenario: dark
          Given a lamp -> $A
          Then $A isn't lit
  ````
- **WHEN** in $F dialekt is run with "run lamps.feature" -> $r
- **THEN** $r.status equals 2
- **AND** $r.output equals ""
- **AND** $r.errors equals "lamps.feature: no testbed is given, and lamps v0 needs one"

### Requirement: Paths begin at the root
The paths in a specification SHALL begin at the git root of the folder that `dialekt` is run in, or at the folder that
is given with `--root-path`. If there is neither, nothing runs, and the status is 2. The files of the specifications are
named from the folder that `dialekt` is run in.

#### Scenario: Another root
- **GIVEN** a folder: -> $F
  ````
  files:
    lib/size.yaml: |
      language: sizes
      about: What the sizes of parts are called.
      values:
        - name: size
          type: int
          means: How long a part is.
    lib/size.feature: |
      Feature: sizes
        Uses:
          data v0
          /size.yaml

        Scenario: one
          Then 1 equals 1
  ````
- **WHEN** in $F dialekt is run with "run lib/size.feature -- sh testbed" -> $git
- **AND** in $F dialekt is run with "run --root-path lib lib/size.feature -- sh testbed" -> $given
- **THEN** $git.status equals 2
- **AND** $git.errors equals:
  ````
  |
    lib/size.feature:4: /size.yaml: unknown vocabulary: /size.yaml can't be read: No such file or directory (os error 2)
  ````
- **AND** $given.output equals "1 of 1 scenarios pass"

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
- **WHEN** in $F dialekt is run with "run sums.feature -- sh broken" -> $broken
- **AND** in $F dialekt is run with "run sums.feature -- ./nothing" -> $nothing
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
          /words/lamps.yaml

        Scenario: dark
          Given a lamp -> $A
          Then $A isn't lit
    leaky: |
      sh testbed
      exit 3
  ````
- **WHEN** in $F dialekt is run with "run dark.feature -- sh leaky" -> $r
- **THEN** $r.status equals 1
- **AND** $r.output equals "1 of 1 scenarios pass"
- **AND** $r.errors equals "the testbed didn't end well: exit status: 3"

### Requirement: A command that can't be understood says how to write it
Without `run` and a specification behind it, or with a word that begins with a dash and isn't known, nothing SHALL run.
The status is 2 and the errors show how the command is written.

#### Scenario: Commands that aren't
- **GIVEN** a folder -> $F
- **WHEN** in $F dialekt is run with "" -> $empty
- **AND** in $F dialekt is run with "run a.feature --fast" -> $unknown
- **AND** in $F dialekt is run with "run -- ./testbed" -> $none
- **THEN** $empty.status equals 2
- **AND** $unknown.status equals 2
- **AND** $none.status equals 2
- **AND** $empty.errors equals:
  ````
  |
    usage: dialekt run [--root-path <folder>] <specification>... [-- <testbed> [<argument>...]]
  ````
- **AND** $unknown.errors equals $empty.errors
- **AND** $none.errors equals $empty.errors
