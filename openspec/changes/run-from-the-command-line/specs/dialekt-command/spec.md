## Purpose
Says how `dialekt` is run from the command line: what it is given, what it prints, and when it says that all is well. The
scenarios are written in dialekt.

It is run in a folder with files. Each folder in these scenarios also has a folder `words`, with the vocabularies
`lamps v0` and `rooms v0` of dialekt's own specification in `lamps-v0.txt` and `rooms-v0.txt`, and a file `testbed`, a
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
  |
    Kinds
      folder: files <map>
      run: status <int>, output <str>, errors <str>
    Actions
      the vocabulary <str> is read -> <str>
      in <folder> dialekt is run with <str> -> <run>
  ````

### Requirement: Specifications are run with a testbed
`dialekt` SHALL be given the files of one or more specifications, then a folder of vocabularies and, after `--`, the
command that starts the testbed. It runs every scenario of every specification with it. Each file in the folder is a
vocabulary, with its name and version in the file's name. The status is 0 only if every scenario passes, and the last
line of the output says how many do.

#### Scenario: Every scenario passes
- **GIVEN** a folder -> $F:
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
- **THEN** the status of $r equals 0
- **AND** the output of $r equals "3 of 3 scenarios pass"
- **AND** the errors of $r equals ""

#### Scenario: A specification that needs no testbed
- **GIVEN** a folder -> $F:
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
- **THEN** the status of $r equals 0
- **AND** the output of $r equals "1 of 1 scenarios pass"

### Requirement: What stopped a scenario is shown
For each scenario that doesn't pass, the output SHALL have the file and the line of the step that stopped it, the
scenario, the step and the reason, with the values in the step if it wasn't so. The other scenarios still run, and the
status is 1.

#### Scenario: Two of three are stopped
- **GIVEN** a folder -> $F:
  ````
  files:
    lamps.feature: |
      Feature: lamps
        Uses:
          data v0
          lamps v0

        Scenario: moved
          Given a lamp with {label: Desk} -> $A
          Then the label of $A equals "Sofa"

        Scenario: lost
          Given a lamp -> $A
          When $A gets lost
          Then $A isn't lit

        Scenario: dark
          Given a lamp -> $A
          Then $A isn't lit
  ````
- **WHEN** in $F dialekt is run with "lamps.feature --vocabularies words -- sh testbed" -> $r
- **THEN** the status of $r equals 1
- **AND** the output of $r equals:
  ````
  |
    lamps.feature:8: moved: the label of $A equals "Sofa": isn't so
      the label of $A: Desk
    lamps.feature:13: lost: $A isn't lit: couldn't be answered: the lamp is lost
    1 of 3 scenarios pass
  ````
- **AND** the errors of $r equals ""

### Requirement: Nothing runs until everything can
All specifications SHALL be read before the testbed is started, and before any scenario runs. If one of them can't be
read or has a mistake, or if the testbed doesn't have the words of the vocabularies, nothing runs. The status is then 2,
the errors have every reason, and there is no output.

#### Scenario: Mistakes in two specifications
- **GIVEN** a folder -> $F:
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
- **THEN** the status of $r equals 2
- **AND** the output of $r equals ""
- **AND** the errors of $r equals:
  ````
  |
    lit.feature:7: $A is litt: unknown word: after "$A is" expected lit or switched
    lit.feature:8: $B is lit: unknown name: nobody gave the name $B
    old.feature:3: lamps v9: unknown vocabulary: there is no vocabulary lamps v9
  ````

#### Scenario: A testbed with other words
- **GIVEN** a folder -> $F:
  ````
  files:
    words/doors-v0.txt: |
      Kinds
        door:
    sums.feature: |
      Feature: sums
        Uses:
          data v0

        Scenario: one
          Then 1 equals 1
  ````
- **WHEN** in $F dialekt is run with "sums.feature --vocabularies words -- sh testbed" -> $r
- **THEN** the status of $r equals 2
- **AND** the output of $r equals ""
- **AND** the errors of $r equals:
  ````
  |
    the testbed has other words than the vocabularies
      doors v0: only in the vocabulary: door
  ````

### Requirement: A testbed is a program that says where it is
The first line that a testbed prints SHALL be its address, such as `127.0.0.1:8080`, and whatever it prints later is
shown among the errors. It ends when its standard input ends, which is after the last scenario, or when `dialekt` itself
has ended. If it ends before it gave an address, nothing runs. If it ends badly later, the status is 1 even when every
scenario passes.

#### Scenario: Testbeds that don't start
- **GIVEN** a folder -> $F:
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
- **THEN** the status of $broken equals 2
- **AND** the output of $broken equals ""
- **AND** the errors of $broken equals "the testbed ended before it gave its address: exit status: 3"
- **AND** the status of $nothing equals 2
- **AND** the errors of $nothing equals "the testbed doesn't start: ./nothing: No such file or directory (os error 2)"

#### Scenario: A testbed that ends badly
- **GIVEN** a folder -> $F:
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
- **THEN** the status of $r equals 1
- **AND** the output of $r equals "1 of 1 scenarios pass"
- **AND** the errors of $r equals "the testbed didn't end well: exit status: 3"

### Requirement: A command that can't be understood says how to write it
Without a specification, with a word that begins with a dash and isn't known, or with only one of the vocabularies and
the testbed, nothing SHALL run. The status is 2 and the errors show how the command is written.

#### Scenario: Commands that aren't
- **GIVEN** a folder -> $F
- **WHEN** in $F dialekt is run with "" -> $empty
- **AND** in $F dialekt is run with "a.feature --fast" -> $unknown
- **AND** in $F dialekt is run with "a.feature --vocabularies words" -> $half
- **THEN** the status of $empty equals 2
- **AND** the status of $unknown equals 2
- **AND** the status of $half equals 2
- **AND** the errors of $empty equals:
  ````
  |
    usage: dialekt <specification>...
           dialekt <specification>... --vocabularies <folder> -- <testbed> [<argument>...]
  ````
- **AND** the errors of $unknown equals the errors of $empty
- **AND** the errors of $half equals the errors of $empty
