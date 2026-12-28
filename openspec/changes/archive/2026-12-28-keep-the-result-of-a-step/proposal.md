## Why

A step that reads, tries or introduces something gives one thing or value, and the next steps are about it. Today it is
named in the middle of the sentence, and in three ways: `the label of <lamp> is read as <new str>`, `a lamp $A with watts
40`, and `… and get an answer $answer`. So the sentence of a domain is mixed with what the language needs, and a result
can't be used without a name. The properties of a new thing have a grammar of their own too, with commas and "and",
although every other value in dialekt is YAML.

Giving something a name is the same in every domain, so it belongs to the language. The latest result is always
`$result`, and an arrow at the end of any step gives it a name that lasts. Properties are a YAML map.

Task: [dialekt#15](https://github.com/tunnel49/dialekt/issues/15), part of
[loom#284](https://github.com/tunnel49/loom/issues/284).

## What Changes

```
Given a lamp with {watts: 40, label: Desk} -> $A
When the label of $A is read
Then $result equals "Desk"

Given a room
When $result gets a lamp with {watts: 60} -> $B
Then $B isn't lit
```

- An action's pattern says what it gives with the same arrow: `the label of <lamp> is read -> <str>`.
- A step that introduces a thing gives it as its result, `$R gets a lamp` as well as `Given a lamp`.
- Properties that are too long for the line stand under the step as a block: `Given a lamp -> $A:`.
- **BREAKING**: a name inside a sentence, as in `a lamp $A`, and `with watts 40 and label "Desk"` are gone.
- **BREAKING**: `<new str>`, and every other `<new …>` with a type, is gone. `<new lamp>` stays.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `dialekt`: `$result`, the arrow, and properties as a map. Nearly every requirement changes, since its examples introduce
  a lamp. The rules that are new stand under "ADDED Requirements".
- `dialekt-http`: its examples are written in the new form. What is asked and answered stays the same, and a pattern is
  still sent as the vocabulary writes it, with its arrow.

## Limits to hold to

- Whether a step gives a result, and of which type or kind, is known from its pattern. So a mistake with `$result` or the
  arrow is told before anything runs.
- A step with a mistake may have given a result, so a later `$result` isn't told as an unknown name.
- A step gives its properties on the line or in a block, never both.
- The clash check stays exact: the name behind the arrow and the block with properties are part of what a sentence can be.
- Plain Rust, small, and no package is added.

## Impact

- `crates/dialekt`, `README.md`, and the tests of `crates/dialekt` and `crates/dialekt-http`, where the examples are
  written in the old form.
- The waiting change `run-from-the-command-line` is written in the new form here too, so it is built after this one.
