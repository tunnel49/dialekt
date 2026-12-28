## Why

A step that reads or tries something has a result, and the next steps are about it. Today the sentence of the domain has
to name that result itself: `the label of <lamp> is read as <new str>`. So every domain writes the same thing in its own
way, the sentence can't be used without a name, and a result that is a thing has to say its kind in the middle, as in
`… and get an answer $answer`. That makes sentences longer and says nothing about the domain.

Naming a result is the same in every domain, so it belongs to the language. The latest result is always `$result`, and
`as $x` at the end of a step gives it a name that lasts.

Task: [dialekt#15](https://github.com/tunnel49/dialekt/issues/15), part of
[loom#284](https://github.com/tunnel49/loom/issues/284).

## What Changes

```
When the label of $A is read
Then $result equals "Desk"

When the label of $A is read as $a
And the label of $B is read as $b
Then $a doesn't equal $b
```

- An action's pattern says what it gives after an arrow: `the label of <lamp> is read -> <str>`. The arrow never stands
  in a step.
- **BREAKING**: `<new str>`, and every other `<new …>` with a type, is gone. `<new lamp>` stays for a thing that a step
  introduces or finds, as in `$R gets a lamp $B with watts 60`: its name stands before its properties, and it is no result.
- **BREAKING**: no pattern ends in `as` and a place.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `dialekt`: `$result`, `as` at the end of a step, and the arrow in a pattern.
- `dialekt-http`: the patterns in its examples are written with the arrow. What is asked and answered stays the same, and
  a pattern is still sent as the vocabulary writes it, with its arrow.

## Limits to hold to

- Whether a step gives a result, and of which type or kind, is known from its pattern. So a mistake with `$result` or `as`
  is told before anything runs.
- A step with a mistake may have given a result, so a later `$result` isn't told as an unknown name.
- A pattern has an arrow or a `<new …>`, never both, since a module gives one thing back.
- Plain Rust, small, and no package is added.

## Impact

- `crates/dialekt`, and the vocabularies in the tests of both `crates/dialekt` and `crates/dialekt-http`.
- The waiting change `run-from-the-command-line` is written in the new form here too, so it is built after this one.
