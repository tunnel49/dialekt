Feature: tasks
  Says how the command `dialekt put` takes the change of an approved Task, which is the Task's artifact `Change`, and
  writes it into a repository before the work on the Task begins.

  It writes everything or nothing. Each error says in which line of the change it is, and has one of the causes in
  [changes](../changes/changes.feature), or one of these:

  - no file: a block has no path above it, the path isn't one below `dialekt/`, or the change is empty.
  - stray text: a line is neither the path of a file nor part of the block below it.

  Uses:
    /dialekt/dsl/data.yaml
    /dialekt/dsl/dialekt.yaml

  Rule: A change is files and nothing else
    Each file SHALL be given by its path between backticks, on a line of its own, and a block below it. The path begins
    with `dialekt/`. For a file below `dialekt/spec/` that ends in `.feature`, the block is a change with marks. Any other
    file, such as a language, is given whole. A file that goes away SHALL be given by its path with an `x` in front, and
    no block. Any other text is an error, also a comment that GitHub doesn't show.

    @task_124
    Scenario: A specification, a language and an example that belongs to a scenario
      Given a repository: -> $R
        ```
        files:
          dialekt/spec/lamps/lamps.feature: |
            Feature: lamps

              Rule: A lamp gives light

                @task_7
                Scenario: a new lamp
                  Given a lamp
                  Then $result isn't lit
          dialekt/dsl/lamps.yaml: "language: lamps"
        ```
      When the change of Task 70 is put into $R:
        """
        |
          `dialekt/spec/lamps/lamps.feature`

          ```gherkin
          Feature: lamps

            Rule: A lamp gives light

              + Scenario: two lamps
                Given a lamp -> $A
                And a lamp -> $B
                Then $B isn't lit
          ```

          `dialekt/dsl/lamps.yaml`

          ```yaml
          language: lamps
          version: v1
          ```

          `dialekt/snippets/lamps/two-lamps/before.feature`

          ```gherkin
          Feature: an example without marks
          ```
        """
      Then $R.files equals:
        ```
        dialekt/spec/lamps/lamps.feature: |
          Feature: lamps

            Rule: A lamp gives light

              @task_7
              Scenario: a new lamp
                Given a lamp
                Then $result isn't lit

              @task_70
              Scenario: two lamps
                Given a lamp -> $A
                And a lamp -> $B
                Then $B isn't lit
        dialekt/dsl/lamps.yaml: |
          language: lamps
          version: v1
        dialekt/snippets/lamps/two-lamps/before.feature: |
          Feature: an example without marks

        ```
      And $result.printed equals:
        ```
        - dialekt/spec/lamps/lamps.feature
        - dialekt/dsl/lamps.yaml
        - dialekt/snippets/lamps/two-lamps/before.feature
        ```
      And $result.errors is empty

    @task_70
    Scenario: Text between the files
      Given a repository -> $R
      When the change of Task 70 is put into $R:
        """
        |
          The rooms get lamps.

          <!-- Nobody sees this on GitHub. -->

          ```gherkin
          + Feature: rooms
          ```
        """
      Then $R isn't changed
      And $result.errors equals:
        | line | cause      |
        |------|------------|
        | 1    | stray text |
        | 3    | stray text |
        | 5    | no file    |

    @task_122
    Scenario: A specification and its language go away
      Given a repository: -> $R
        ```
        files:
          dialekt/spec/lamps/lamps.feature: |
            Feature: lamps

              Scenario: a new lamp
                Given a lamp
                Then $result isn't lit
          dialekt/dsl/lamps.yaml: "language: lamps"
          dialekt/dsl/rooms.yaml: "language: rooms"
        ```
      When the change of Task 70 is put into $R:
        """
        |
          x `dialekt/spec/lamps/lamps.feature`

          x `dialekt/dsl/lamps.yaml`

          `dialekt/dsl/rooms.yaml`

          ```yaml
          language: rooms
          version: v1
          ```
        """
      Then $R.files equals:
        ```
        dialekt/dsl/rooms.yaml: |
          language: rooms
          version: v1

        ```
      And $result.printed equals:
        ```
        - x dialekt/spec/lamps/lamps.feature
        - x dialekt/dsl/lamps.yaml
        - dialekt/dsl/rooms.yaml
        ```
      And $result.errors is empty

  Rule: What is new or replaced gets the Task's tag
    Every scenario that a Task brings or replaces SHALL get the tag `@task_` with the Task's number, right above its
    name. If the Task gives it a tag of that kind already, it keeps that one: then it only gets another form, and its
    reasons are in the older Task.

    @task_70
    Scenario: A new specification, and one in another form
      Given a repository: -> $R
        ```
        files:
          dialekt/spec/lamps/lamps.feature: |
            Feature: lamps

              @task_7
              Scenario: a new lamp
                Given a lamp -> $A
                Then $A isn't lit
        ```
      When the change of Task 70 is put into $R:
        """
        |
          `dialekt/spec/lamps/lamps.feature`

          ```gherkin
          Feature: lamps

            @task_7
            ~ Scenario: a new lamp
              Given a lamp
              Then $result isn't lit
          ```

          `dialekt/spec/rooms/rooms.feature`

          ```gherkin
          + Feature: rooms

            Rule: A room is dark until it has a lamp

              @slow
              Scenario: an empty room
                Given a room
                Then $result isn't lit
          ```
        """
      Then $R.files equals:
        ```
        dialekt/spec/lamps/lamps.feature: |
          Feature: lamps

            @task_7
            Scenario: a new lamp
              Given a lamp
              Then $result isn't lit
        dialekt/spec/rooms/rooms.feature: |
          Feature: rooms

            Rule: A room is dark until it has a lamp

              @slow
              @task_70
              Scenario: an empty room
                Given a room
                Then $result isn't lit

        ```
      And $result.errors is empty

  Rule: A change that doesn't fit writes nothing
    The command SHALL find every error in all files of a change before it writes anything, and write nothing if there is
    one. A change that has a file twice has an error too, a taken name.

    @task_70
    Scenario: Errors in several files
      Given a repository: -> $R
        ```
        files:
          dialekt/spec/lamps/lamps.feature: |
            Feature: lamps

              Scenario: a new lamp
                Given a lamp
                Then $result isn't lit
        ```
      When the change of Task 70 is put into $R:
        """
        |
          `dialekt/spec/lamps/lamps.feature`

          ```gherkin
          Feature: lamps

            x Scenario: two lamps

            + Scenario: a new lamp
              Given a lamp
              Then $result isn't lit
          ```

          `docs/design.md`

          ```markdown
          # Design
          ```

          `dialekt/spec/rooms/rooms.feature`

          ```gherkin
          Feature: rooms

            + Scenario: an empty room
              Given a room
              Then $result isn't lit
          ```

          `dialekt/spec/lamps/lamps.feature`

          ```gherkin
          Feature: lamps

            x Scenario: a new lamp
          ```
        """
      Then $R isn't changed
      And $result.errors equals:
        | line | cause         |
        |------|---------------|
        | 6    | not there     |
        | 8    | already there |
        | 13   | no file       |
        | 22   | not there     |
        | 29   | taken name    |

    @task_122
    Scenario: Files that can't go away
      Given a repository: -> $R
        ```
        files:
          dialekt/dsl/lamps.yaml: "language: lamps"
          dialekt/dsl/rooms.yaml: "language: rooms"
        ```
      When the change of Task 70 is put into $R:
        """
        |
          x `dialekt/dsl/doors.yaml`

          x `docs/design.md`

          x `dialekt/dsl/lamps.yaml`

          x `dialekt/dsl/lamps.yaml`

          x `dialekt/dsl/rooms.yaml`

          ```yaml
          language: rooms
          ```
        """
      Then $R isn't changed
      And $result.errors equals:
        | line | cause      |
        |------|------------|
        | 1    | not there  |
        | 3    | no file    |
        | 7    | taken name |
        | 11   | no file    |
