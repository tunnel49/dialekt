# How dialekt works

This is dialekt's design as it is on `main`. A pull request that changes the design updates this page. What is planned
is in the [issues](https://github.com/tunnel49/dialekt/issues), each with its own design.

What dialekt does, scenario by scenario, is in [`dialekt/spec/`](../dialekt/spec/README.md). Why something was chosen is
in the [decision records](decisions/README.md).

## The parts

`crates/gherkin` reads Gherkin and knows nothing about dialekt. `crates/dialekt` is the language: it reads a
specification, finds its mistakes and runs it. `crates/dialekt-http` asks code outside Rust.

## From a specification to a result

A specification names its languages. A language is a file in YAML that gives each sentence a function to call. dialekt
first checks every step against those files, and runs nothing if one doesn't fit. Then it runs each scenario from an
empty start, and asks the code behind the language one question for each step that needs an answer. A step that fails
stops its scenario, and the result says where and why.

## The folders

dialekt's own specifications are in:

```
dialekt/
  spec/<area>/   a README on what the area is about, and its features
  dsl/           the languages
```

An area is named after what the software does, never after a Task, and areas are one level deep. A language belongs to
no area, since several can use it.

## Tags

A scenario names the Task that last changed what it says, such as `@task_55`, so whoever reads it can find the
reasoning. A Task that only rewrites the form keeps the tag that is there. Not every scenario has a tag yet. `@slow`
marks a scenario that takes long. dialekt itself gives no tag a meaning.

## One test for each scenario

`cargo test --test spec` runs dialekt's own specifications, each scenario as a test. The ordinary tests are apart from
them. `task_55` behind the command runs one Task's scenarios, and a Task that no scenario names is an error, so that a
run of nothing never passes. A feature that no test would run is an error too. The scenarios of `gherkin` are prose with
ordinary tests, until a language has their sentences.

## Changing a specification

A Task holds what changes, written like the specification, with the marks `+`, `~` and `x`. `dialekt::change` works out
the new text, or says what doesn't fit.

## Code in another language

It can answer over HTTP, as a program of its own beside the code. dialekt asks it the same questions as code in Rust.

## OpenSpec

`openspec/specs/` has the same specifications in OpenSpec's form, and both are run. A scenario that is changed is taken
out there. [dialekt#52](https://github.com/tunnel49/dialekt/issues/52) removes the folder.
