Feature: go
  Says how a Go repository runs its specifications.

  Rule: Every scenario is a Go test
    The package SHALL run every feature below `dialekt/spec/` in the repository, each scenario as a subtest. Its name has
    the scenario's tags, the path of its feature and its own name.

    @task_60
    Scenario: Scenarios with and without tags
      Given a repository with the feature `tally/counting`, in which "Empty input" has the tags task_55 and slow, and "One line" has none
      When `go test` runs
      Then there are the subtests `task_55,slow/tally/counting/Empty_input` and `-/tally/counting/One_line`

    @task_60
    Scenario: A scenario that fails
      Given a repository with a scenario that isn't so
      When `go test` runs
      Then its subtest fails, with the file and the line of the step

    @task_60
    Scenario: A function that the test file doesn't have
      Given a repository whose language calls a function that its test file doesn't give
      When `go test` runs
      Then the test fails and names the function

  Rule: Go's own options pick the scenarios
    `-run` SHALL pick scenarios by their tags and names. A Task in it that no scenario has is an error, so that a run of
    nothing never passes. `-short` leaves out the scenarios with the tag `@slow`.

    @task_60
    Scenario: The scenarios of one Task
      Given scenarios with the tags task_55 and task_551
      When `go test -run 'TestSpec/\btask_55\b'` runs
      Then only the one with task_55 runs

    @task_60
    Scenario: A Task that no scenario has
      When `go test -run 'TestSpec/\btask_7\b'` runs, and no scenario has that tag
      Then the test fails and says so

    @task_60
    Scenario: Without the slow ones
      When `go test -short` runs
      Then a scenario with the tag slow is skipped, and the others run

  Rule: Go's cache never hides a change
    The tests SHALL run again after a change in a feature, in a language or in the code behind the sentences.

    @task_60
    Scenario: A changed specification
      Given a repository whose tests have passed and are in Go's cache
      When a feature is changed, or a new one is added
      Then the next `go test` runs them again

  Rule: A path begins at the git root
    A language file in the repository is named by its path from the git root, as in every language. Where there is no git
    root, such as in an unpacked archive, a path SHALL begin at the folder that has `dialekt/spec/`. A file outside the
    Go module is refused, unless `-count=1` is given, since Go's cache would hide its changes.

    @task_86
    Scenario: Specifications in a folder of the repository
      Given a git repository with the folder `tally/dialekt/`, and a specification there that names `/tally/dialekt/dsl/tally.yaml`
      When `go test` runs in `tally/`
      Then the specification passes

    @task_86
    Scenario: A copy without git
      Given a folder without a git root, and a specification in its `dialekt/spec/` that names `/dialekt/dsl/tally.yaml`
      When `go test` runs
      Then the specification passes

    @task_86
    Scenario: A language file outside the Go module
      Given a specification that names a language file in the git repository, but outside the Go module
      When `go test` runs
      Then the test fails, and says that `-count=1` helps

  Rule: An area can be left to other tests
    The test file can name areas that ordinary tests cover, such as those that are still prose. An area is a folder below
    `dialekt/spec/`. The scenarios of such an area SHALL be skipped, and the scenarios of every other area run, so a new
    area is never left out by accident. A name that no area has is an error.

    @task_128
    Scenario: An area that other tests cover
      Given a repository with the area `tally`, in a language, and the area `houses`, in prose
      And a test file that leaves `houses` to other tests
      When `go test` runs
      Then the scenarios of `tally` run, those of `houses` are skipped, and the test passes

    @task_128
    Scenario: An area in prose that nobody has named
      Given a repository with the area `houses`, in prose, and a test file that doesn't name it
      When `go test` runs
      Then the scenarios of `houses` fail

    @task_128
    Scenario: A name that no area has
      Given a test file that leaves `houses` to other tests, in a repository without that area
      When `go test` runs
      Then the test fails and names the area
