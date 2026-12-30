# Specifications

What dialekt does, in feature files. Each folder is an area, named after what dialekt does there and never after the work
that led to it. Its README says what the area is about.

- [dialekt](dialekt/README.md): the language itself
- [changes](changes/README.md): what a Task changes in a specification
- [testbeds](testbeds/README.md): asking a program in any language
- [embedded](embedded/README.md): running inside a program in any language
- [go](go/README.md): the package for Go
- [gherkin](gherkin/README.md): reading Gherkin

The features are written in two languages, which are in the folder [dsl](../dsl), beside this one: `dialekt` has the
words for all that dialekt does, and `data` compares values, for any repository that uses dialekt.

A long text can stand in a file in [snippets](../snippets), in a folder for its area and one for its scenario.

A step that uses what the step before it gave says `$result`. An arrow with a name, such as `-> $original`, is only for
what is needed later.

`openspec/` still has the specifications as they were, and is frozen. What stands here holds. A comment above a scenario
names the old one that it came from. The old ones are run too, as long as their words are still in the language.
