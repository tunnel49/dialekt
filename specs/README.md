# Specifications

What dialekt does, in feature files. There is one folder for each thing that it does, never for the work that led to it.
Beside the features in a folder is the page of the language that they are written in.

- [dialekt](dialekt/README.md): the language itself, and how a specification in it runs
- [changes](changes/changes.feature): what a Task changes in a specification
- [testbeds](testbeds/testbeds.feature): asking a program in any language over HTTP
- [gherkin](gherkin/gherkin.feature): reading Gherkin. It has no language yet, so ordinary tests stand in for its scenarios

While `openspec/` is there, a comment above each scenario names the one it came from, and both are run. A Change to a
scenario is written here, and the old one is taken out of `openspec/` in the same pull request.
