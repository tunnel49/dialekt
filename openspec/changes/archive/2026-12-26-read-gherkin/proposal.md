## Why

dialekt reads specifications that are written in Gherkin. Cucumber, whose format it is, has no parser in Rust. The one
from Rust's own community stops at the first line it can't read and tells the wrong line for a table row that is too
short. Whoever writes a specification then has to look for the mistake, and that is where a language for specifications
has to be at its best. Nor will the language that dialekt is to be written in later have a Gherkin parser.

So dialekt gets a small one of its own. The danger is that it drifts away from Gherkin without anyone noticing. It is
therefore checked against the test files that Cucumber publishes for parsers: what it reads, it reads as Cucumber does,
and everything else it refuses.

Task: [dialekt#2](https://github.com/tunnel49/dialekt/issues/2), part of [loom#284](https://github.com/tunnel49/loom/issues/284).

## What Changes

The package `gherkin` in `crates/gherkin` reads a feature from a text, or tells every line that it can't read. It
covers the part of Gherkin that dialekt uses, and says by name what it doesn't have.

## Capabilities

### New Capabilities

- `gherkin`: which part of Gherkin is read, what comes out of it, and what is told about a line that can't be read.

### Modified Capabilities

None.

## Where it differs from Cucumber on purpose

| Gherkin has | This parser |
|---|---|
| Tags, scenario outlines with their examples, and a step that begins with `*` | Refuses them by name |
| Other words for Feature and Scenario, such as Example | Refuses them by name |
| Keywords in 70 languages | Reads English, and refuses `# language:` with any other |
| Free text under a scenario or a background | Refuses it: that is where a misspelled first step would go unnoticed |
| A media type behind the marks of a block, and a block and a table under one step | Refuses both |
| A file without a feature | Refuses it |

All of them can be added later without changing what is read today. Free text under a feature or a rule can still hide
a misspelled heading, as in Cucumber. dialekt notices when that leaves nothing to run.

## Limits to hold to

- The package knows nothing about dialekt, not in its code, its messages or its names. It uses no other package, except
  that its tests use `yaml_serde` to read Cucumber's JSON.
- It gives plain data and runs nothing: groups of steps with their lines, keywords, texts, blocks and tables. A keyword
  is Given, When or Then, since "And" and "But" go on with the one above.
- A text in a block or a cell comes out as it stands. What it means, YAML for one, is up to the caller.
- A mistake is a line number and a sentence. The numbers count from 1 in the text that was given.
- Plain Rust, without macros of its own and without regular expressions. A trial came to about 200 lines.
- Cucumber's files are in `crates/gherkin/tests/cucumber/` already, since the agent has no network. They aren't changed.

## Impact

- `crates/gherkin/` only. dialekt itself uses it in a later change.
- Nothing is published outside this repository.
