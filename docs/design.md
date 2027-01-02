# How dialekt works

This is dialekt's design as it is on `main`. A pull request that changes the design updates this page. What is planned
is in the [issues](https://github.com/tunnel49/dialekt/issues), each with its own design.

What dialekt does, scenario by scenario, is in [`dialekt/spec/`](../dialekt/spec/README.md). Why something was chosen is
in the [decision records](decisions/README.md).

## The parts

`crates/gherkin` reads Gherkin and knows nothing about dialekt. `crates/dialekt` is the language: it reads a
specification, finds its errors and runs it. `crates/dialekt-http` asks code outside Rust. `crates/dialekt-embedded`
puts all of it into one WebAssembly file, for a program in another language. `go/` is the package for Go that has this
file inside, and `release/` releases it. `crates/dialekt-command` is the command `dialekt`. It can do one thing
so far: `dialekt put` writes the change of an approved Task into the specifications.

## From a specification to a result

A specification names its languages. A language is a file in YAML that gives each sentence a function to call. dialekt
first checks every step against those files, and runs nothing if one doesn't fit. Then it runs each scenario from an
empty start, and asks the code behind the language one question for each step that needs an answer. A step that fails
stops its scenario, and the result says where and why.

## How a repository runs its specifications

The repository's own test command does it, such as `cargo test` or `go test`, and nothing is set up before.
dialekt is one of its test packages, with its version where the repository names all others. One test file starts
dialekt and gives it the code behind the sentences. From there it goes like this:

1. The features are found, and each scenario becomes a test of its own.
2. dialekt checks a scenario's steps against the language files.
3. It asks a question for each step, and the code behind the language answers.
4. The scenario's test passes, or fails with the line of the step and why.

dialekt decides what a sentence means and whether an answer will do, so 2 and the verdict in 4 are the same in every
language. The rest differs:

| | Rust | Go | Another language |
|---|---|---|---|
| dialekt is | the crate itself | the package in `go/`, with the WebAssembly file inside | the WebAssembly file, as there is no package yet |
| The features are found by | the repository's test file | the package | the repository's test file |

A path in a specification begins at the git root, whatever the language, so the same specification runs in all of them.

## Where the code answers

**Inside the test**, when the test is in the same language as the code. The test file gives dialekt a function for each
one that the language file calls. It is the ordinary way, since nothing has to be started.

**Over HTTP**, when the code is in another language than the test, or is a system that already runs. A program beside
that code, a testbed, answers the questions. Only a test in Rust can ask one, with `dialekt-http` and the testbed's
address, and starting it is up to that test. In Go, a function that the test file gives can call the system instead.

The questions are the same both ways, and [the specification of testbeds](../dialekt/spec/testbeds/testbeds.feature) has
them. A testbed never brings its own language files: those that a person approved are in the repository.

## The folders

dialekt's own specifications are in:

```
dialekt/
  spec/<area>/                  a README on what the area is about, and its features
  dsl/                          the languages
  snippets/<area>/<scenario>/   the long texts of a scenario, each in a file
```

An area is named after what the software does, never after a Task, and areas are one level deep. A language belongs to
no area, since several can use it.

A step takes such a text with `<-` and its path, in the place of a block. dialekt reads the file together with the
specification, so a missing one is told before anything runs. The files aren't below `spec/`, because every feature there
is run. Each scenario has its own, so a change to a file changes one scenario.

## Tags

A scenario names the Task that last changed what it says, such as `@task_55`, so whoever reads it can find the
reasoning. A Task that only rewrites the form keeps the tag that is there. `@slow` marks a scenario that takes long.
dialekt itself gives no tag a meaning.

## One test for each scenario

`cargo test --test spec` runs dialekt's own specifications, each scenario as a test. The ordinary tests are apart from
them. `task_55` behind the command runs one Task's scenarios, and a Task that no scenario names is an error, so that a
run of nothing never passes. A feature that no test would run is an error too. The test is in `crates/dialekt-command`,
since that crate has all the others below it and the language `dialekt` is about all of them. The scenarios of
`embedded` and `go` are prose with ordinary tests, until a language has their sentences.

## From a Task to the code

What dialekt does changes only through a Task, which is an issue. It goes like this:

1. **Somebody writes the Task.** Its text says why. What changes in the specifications and the languages stands apart
   from it, in the issue's artifact `Change`.
2. **Somebody approves it,** in a comment with a checksum of the title, the text and the change. A comment pinned to the
   Task has the line to copy. A workflow of [loom](https://github.com/tunnel49/loom/blob/main/docs/design.md) then
   signs a copy of all three, with who approved. An edit after that needs a new approval, and until then the copy
   counts and not the edit.
3. **`dialekt put` writes the signed change into the repository,** and gives each scenario that is new or replaced the
   Task's tag.
4. **The factory or a person writes the code,** until the specification passes, and opens a pull request with
   `Closes #N`.
5. **ci compares** what the pull request has with what was approved, and **a person reviews** the rest.

A Task that leaves the specifications alone, such as a refactoring, has no change. A person can build it without a
signature, and its pull request is what gets approved.

### How a change is written

A change is files, each with its path and a block below it. A language or a snippet stands there as a whole. A
specification stands there with marks: `+` for what is new, `~` for what replaces something and `x` for what goes away.
A whole file that goes away has an `x` in front of its path, and no block.
[files](../dialekt/spec/changes/files.feature) and [changes](../dialekt/spec/changes/changes.feature) have the rules. An
error anywhere means that nothing is written.

### What ci refuses

ci looks at every pull request that changes a language, a snippet or a feature in `dialekt/`. It takes the Task from the
pull request's text, puts the signed change into `main` with `main`'s own `dialekt put`, and shows every difference as
an error. So a specification that nobody approved isn't merged by mistake.

- An approval counts when an admin or a maintainer of the repository gave it. That rule is in loom.
- The READMEs are left out, since nothing in them runs. Whoever reviews the pull request reads them.
- A new kind of mark can be used only once the code for it is on `main`.
- Nothing starts the check after an approval or an edit of the pull request's text. Run the failed job again by hand.
- A pull request that leaves the specifications alone isn't compared, even if its Task has a change.
- A pull request that deletes a file there fails, since no change can say so.
- This protects from mistakes, and not from somebody who means harm: a pull request can change ci itself too.

## dialekt inside another program

`crates/dialekt-embedded` is built as one WebAssembly file, which is never on `main`. It asks for nothing by itself: no
files, no network. It hands back a question, and the caller goes on with the answer when it has one, so the code behind
a sentence can be async. A question is for the text of a file that the specification names, or is one that a testbed
gets over HTTP. All of it is JSON, and `src/lib.rs` there has the form.

A scenario runs a step at a time. A step whose question has no answer yet is left, and done again once the answer is
there, with the answers that it already had. So the caller gets no question twice, and a long scenario never starts
over. The same goes for what comes before the first step and for the end.

What every language needs belongs in this core. A package for a language only passes on questions and answers, and names
the tests.

## The Go package

`go/` has the package for Go, with the WebAssembly file inside. It finds `dialekt/spec/` from the folder of the test
upwards, and runs each scenario as a subtest. A subtest's name begins with the scenario's tags, so Go's own `-run` picks
a Task. A Task that no scenario names is an error here too.

Where there is no git root, Rust asks for a root, but `go test` has no place to give one. So for the package, paths then
begin at the folder that has `dialekt/spec/`.

[wazero](https://github.com/tetratelabs/wazero) runs the file, and is the only package that this one needs. What it
compiles is kept in the user's cache folder, since that takes a third of a second.

The test file can name areas that ordinary tests cover, and their scenarios are skipped. So a repository can move to
dialekt one area at a time, with its tests green on the way. A name that no area has is an error.

Go runs a test again only when something changed that it read in its own module. So the package refuses specifications
and language files outside the module, unless `-count=1` turns that cache off.

`go/dialekt.wasm` is ignored by git, so the package can't be fetched from `main`. ci builds the file before it tests the
package.

## Releases

A merge to `main` becomes a version when a title asks for one and something that dialekt ships has changed.
Nobody starts a release: it is the last job of ci on `main`, and the program in `release/` does it.

**The titles** of the commits on `main` since the last version give the number, and the biggest change among them
decides:

| Title | Version |
|---|---|
| `feat`, `revert`, or any kind with `!` | the next minor, v0.3.1 → v0.4.0 |
| `fix`, `perf` | the next patch, v0.3.1 → v0.3.2 |
| the others | none |

The last version is the highest tag. A change that breaks something raises the minor and never the major. Version 1 is
never reached this way: a person decides on it.

**Something shipped must have changed**, whatever the titles say. The job compares two things with the last version: the
Go package with its WebAssembly file, and the Rust crates. The file alone isn't enough, since it leaves out what only
Rust repositories use. Tests in their own files and Markdown files don't count. The same code always gives the same
file, but even a new comment changes it, because it holds line numbers for its error messages.

**A merge without a version of its own** comes along with the next one: a refactoring, or a `fix` that only touched ci.
The title of the second then still counts. When several merges reach `main` together, as from a merge queue, ci runs for
the last one and they become one version. Merges that come one by one never get the same number: their releases run one
after the other, and git refuses a tag that is there already.

**On a pull request**, the check `what-it-releases` says which version its title gives, as `main` is then. It warns when
something shipped changes under a title that asks for no version. It can't see that a title is too small, such as a
`fix` without a `!` that breaks something: that is up to the review.

A version has two tags, which are pushed together or not at all. `v0.4.0` is on the commit on `main`. `go/v0.4.0` is
on a commit that no branch has, which adds the WebAssembly file to the Go package. The tags are the only place with
the number.

Before the tags are pushed, the release is made in a copy, and a small Go repository gets the package from there and
runs its specification. The file is the one that ci's tests used. A failure leaves no tag, and the next release makes
up for it. Every pull request makes such a trial too.

Releases run one after the other, and a commit that is in a release already gets none. A version can't be taken back,
since Go's public proxy keeps it, so what is wrong in one is corrected by the next.
