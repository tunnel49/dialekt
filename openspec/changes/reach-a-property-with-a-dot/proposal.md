## Why

A step often says something about one part of a thing or a value. Today that part is reached with words, as in
`the watts of $A equals 40`. This works for a thing, and one step deep. It can't look into a map, so a sentence that
gives several values at once needs a sentence of its own for each of them. It can't stand in the braces of a new thing
either: `{label: the label of $A}` has to be refused, since YAML would read it as a text.

One way to reach into anything replaces all of that: `$A.watts`. It is only names joined by dots. Anything more, such as
an index or a function, would put logic into specifications, and they would be harder to read.

Task: [dialekt#18](https://github.com/tunnel49/dialekt/issues/18), part of
[loom#284](https://github.com/tunnel49/loom/issues/284).

## What Changes

```
When $Anna trades with $Omar -> $trade
Then $trade.price equals 40
And $trade.buyer.name equals "Anna"

Given a lamp with {label: $A.label}
```

- `$A.watts` stands wherever a value or a thing can.
- **BREAKING**: `the watts of $A` is gone, so there is one way to say it.
- **BREAKING**: the name of a kind's property has no spaces, so that it can stand behind a dot: `due_day`, not `due day`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `dialekt`: properties are reached with a dot. Most requirements change, since their examples read a property. The rule
  that is new stands under "ADDED Requirements". Two properties of `dialekt v0` get new names, `shown_values` and
  `openspec_text`, and the example vocabulary `stage v0` gets a map and a thing as properties.
- `dialekt-http`: its examples are written in the new form. What is asked and answered stays the same: a testbed is asked
  for one property of one thing at a time, and never for what is inside a map.

## Limits to hold to

- It is built after `keep-the-result-of-a-step`, whose words the requirements here already have.
- No index, function, condition, default or `{{ }}`.
- What is known from the vocabularies is told before anything runs: the properties of a kind, also behind several dots.
- What a map holds is checked when the step is reached. A value of the wrong type never gets to a module.
- In a block and in quotes, `$A.watts` is a text. A name behind an arrow has no dots.
- Plain Rust, small, and no package is added.

## Impact

- `crates/dialekt`, `README.md`, and the tests of `crates/dialekt` and `crates/dialekt-http`.
- The waiting change `run-from-the-command-line` is written in the new form here too, so it is built after this one.
