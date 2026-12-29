# Specifications

What dialekt does, in feature files. Each folder is an area, named after what dialekt does there and never after the work
that led to it. Its README says what the area is about.

- [dialekt](dialekt/README.md): the language itself
- [changes](changes/README.md): what a Task changes in a specification
- [testbeds](testbeds/README.md): asking a program in any language
- [embedded](embedded/README.md): running inside a program in any language
- [go](go/README.md): the package for Go
- [gherkin](gherkin/README.md): reading Gherkin

The languages that the features are written in are in the folder [dsl](../dsl), beside this one. An area can use
several of them, and a language can be used in several areas, and in other repositories.

While `openspec/` is there, a comment above each scenario names the one that it came from, and both sides are run. A
Change to a scenario is written here, and the old one is taken out of `openspec/` in the same pull request.
