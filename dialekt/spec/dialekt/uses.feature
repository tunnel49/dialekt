Feature: uses
  Says how a specification lists the languages that its sentences come from, and where dialekt finds them. What all
  these features share is in [README.md](README.md).

  Uses:
    /dialekt/dsl/data.yaml
    /dialekt/dsl/dialekt.yaml

  Rule: A specification names its vocabularies
    A specification SHALL list the vocabularies that its sentences come from, under a line `Uses:` above its first
    scenario: on each line a name and a version, or the path of a page. The list stands once and ends at a blank line.
    Two vocabularies on the list clash when they bring the same kind or could claim the same sentence, whether the
    specification uses it or not. A vocabulary can use a kind that another one on the list brings. A mistake in the list
    is told before any step is read.

    # From OpenSpec: dialekt / Two vocabularies in one specification
    @task_3
    Scenario: Two vocabularies in one specification
      Given a specification: -> $S
        ```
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
        ```
      When $S is run
      Then $S passes

    # From OpenSpec: dialekt / A sentence from a vocabulary that isn't listed
    @task_3
    Scenario: A sentence from a vocabulary that isn't listed
      Given a specification: -> $S
        ```
        text: |
          Feature: lamps
            Uses:
              lamps v0

            Scenario: a room
              Given a lamp -> $A
              And a room -> $R
              Then $A isn't lit
        ```
      When $S is read
      Then $S.mistakes equals:
        | at           | word | cause        |
        |--------------|------|--------------|
        | a room -> $R | room | unknown word |

    # From OpenSpec: dialekt / Lines that don't belong on the list
    @task_3
    Scenario: Lines that don't belong on the list
      Given a specification: -> $S
        ```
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
        ```
      When $S is read
      Then $S.mistakes equals:
        | at               | word    | cause              |
        |------------------|---------|--------------------|
        | candles v0       | candles | unknown vocabulary |
        | lamps v9         | v9      | unknown vocabulary |
        | rooms v0         | rooms   | taken name         |
        | lamps            |         | stray line         |
        | "- data v0"      |         | stray line         |
        | data v0 as lamps | lamps   | taken name         |
        | "Uses:"          |         | stray line         |
      And $S.lines equals:
        ```
        [3, 4, 6, 7, 8, 9, 11]
        ```

    # From OpenSpec: dialekt / Two vocabularies with the same sentence
    @task_24
    Scenario: Two vocabularies with the same sentence
      Given a vocabulary: -> $V
        ```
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
        ```
      And a specification: -> $S
        ```
        text: |
          Feature: lamps
            Uses:
              lamps v0
              torches v0

            Scenario: a lamp
              Given a lamp -> $A
              Then $A isn't lit
        ```
      And a specification: -> $T
        ```
        scenarios: |
          Scenario: a lamp
            Given a lamp -> $A
            Then $A isn't lit
        ```
      When $S is read
      Then $S.mistakes equals:
        | at      | word | cause |
        |---------|------|-------|
        | "Uses:" |      | clash |
      When $T is read
      Then $T isn't refused

    # From OpenSpec: dialekt / A kind from a vocabulary that isn't listed
    @task_3
    Scenario: A kind from a vocabulary that isn't listed
      Given a specification: -> $S
        ```
        text: |
          Feature: lamps
            Uses:
              rooms v0

            Scenario: an empty room
              Given a room -> $R
              Then $R doesn't have a lamp
        ```
      When $S is read
      Then $S.mistakes equals:
        | at      | word | cause        |
        |---------|------|--------------|
        | "Uses:" | lamp | unknown kind |

  Rule: A vocabulary can be listed under a name
    Two vocabularies that clash SHALL work together when one is listed under a name, as in `stage v0 as theatre`. Each
    of its sentences then says so, as in `on theatre: $A is lit`, for its own step only. A thing keeps the kind that it
    was introduced with, and a lamp of the theatre is no other lamp. A vocabulary under a name can use the kinds of
    those without one, but not the other way around. A property can be read in any step. No pattern begins like `on
    theatre:`.

    # From OpenSpec: dialekt / Two kinds of lamp in one specification
    @task_3
    Scenario: Two kinds of lamp in one specification
      Given a specification: -> $S
        ```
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
        ```
      When $S is run
      Then $S passes

    # From OpenSpec: dialekt / Sentences in the wrong vocabulary
    @task_15
    Scenario: Sentences in the wrong vocabulary
      Given a specification: -> $S
        ```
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
        ```
      When $S is read
      Then $S.mistakes equals:
        | at                                          | word  | cause              |
        |---------------------------------------------|-------|--------------------|
        | 'on theatre: a lamp with {watts: 40} -> $C' | watts | unknown word       |
        | $B is switched on                           | $B    | wrong kind         |
        | "on theatre: $A is switched on"             | $A    | wrong kind         |
        | "on theatre: $B gets lost"                  | gets  | unknown word       |
        | "on stage: $B is switched on"               | stage | unknown vocabulary |

    # From OpenSpec: dialekt / A kind that only a named vocabulary brings
    @task_3
    Scenario: A kind that only a named vocabulary brings
      Given a specification: -> $S
        ```
        text: |
          Feature: lamps
            Uses:
              lamps v0 as light
              rooms v0

            Scenario: an empty room
              Given a room -> $R
              Then $R doesn't have a lamp
        ```
      When $S is read
      Then $S.mistakes equals:
        | at      | word | cause        |
        |---------|------|--------------|
        | "Uses:" | lamp | unknown kind |

  Rule: A page in the same repository is named by its path
    A line under `Uses:` SHALL also be able to name a page by its path from the root of the repository, such as
    `/words/torches.yaml`, with or without `as`. dialekt opens that file. The code behind it is handed over without a
    page, under the page's `language`, and with its `version` if it has one, which such a page doesn't need. A path that
    begins elsewhere or leads out of the root is refused. A name and a version still mean a vocabulary that is handed
    over with its page, as `data v0` is.

    # From OpenSpec: dialekt / A file in the repository, also under another name
    @task_26
    Scenario: A file in the repository, also under another name
      Given a folder: -> $F
        ```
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
        ```
      And a specification: -> $S
        ```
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
        ```
      And a specification: -> $N
        ```
        text: |
          Feature: torches
            Uses:
              /words/torches.yaml as cellar

            Scenario: in the cellar
              Given on cellar: a torch -> $T
              Then on cellar: $T doesn't burn
        ```
      When $S is run in $F
      And $N is run in $F
      Then $S passes
      And $N passes

    # From OpenSpec: dialekt / Lines that lead to no page
    @task_26
    Scenario: Lines that lead to no page
      Given a folder: -> $F
        ```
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
        ```
      And a specification: -> $S
        ```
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
        ```
      When $S is run in $F
      Then $S.mistakes equals:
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

    # From OpenSpec: dialekt / Two pages with the same name
    @task_26
    Scenario: Two pages with the same name
      Given a folder: -> $F
        ```
        files:
          here/torches.yaml: |
            language: torches
            about: Lights to carry.
          there/torches.yaml: |
            language: torches
            about: Lights to throw.
        ```
      And a specification: -> $S
        ```
        text: |
          Feature: torches
            Uses:
              /here/torches.yaml
              /there/torches.yaml
              /there/torches.yaml as thrown

            Scenario: nothing
              Then 1 equals 1
        ```
      When $S is read in $F
      Then $S.mistakes equals:
        | at                            | word    | cause      |
        |-------------------------------|---------|------------|
        | /there/torches.yaml           | torches | taken name |
        | /there/torches.yaml as thrown |         | clash      |

  Rule: The root is given, or it is the git root
    Paths SHALL begin at the root that dialekt is given. Without one, they begin at the git root of the folder where
    dialekt starts: the nearest folder up from there with a `.git` in it, which is a file in a worktree. If there is no
    such folder either, a path on the list is refused, and the reason says that a `root-path` can be given. A
    specification without a path needs no root.

    # From OpenSpec: dialekt / Where paths begin
    @task_26
    Scenario: Where paths begin
      Given a folder: -> $F
        ```
        files:
          work/.git/HEAD: "ref: refs/heads/main"
          work/lend/src/main.rs: ""
          work/copy/.git: "gitdir: ../.git/worktrees/copy"
          work/copy/lend/main.rs: ""
          elsewhere/notes: ""
        ```
      When the root is looked for from "work/lend/src" in $F -> $above
      And the root is looked for from "work" in $F -> $here
      And the root is looked for from "work/copy/lend" in $F -> $worktree
      And the root "work/lend" is given at "work/lend/src" in $F -> $given
      And the root is looked for from "elsewhere" in $F -> $nowhere
      Then $above equals:
        ```
        {path: work}
        ```
      And $here equals $above
      And $worktree.path equals "work/copy"
      And $given.path equals "work/lend"
      And $nowhere.reason equals "there is no git root here, so give a root-path"
