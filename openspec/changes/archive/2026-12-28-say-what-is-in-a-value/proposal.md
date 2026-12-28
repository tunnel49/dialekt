# Say what is in a value

## Why

A step can give a map or a list, but the page says nothing about what is in it. So a misspelled field, such as
`$answer.reasn`, shows only when the scenario runs. The way around it is to make the answer a kind. Then its fields are
listed, but it is a thing and not a value: it can't be compared as a whole, and the code needs a function that reads each
field.

What a step gives is an object with the fields that matter, and whoever reads the page should see which they are.

Task: [dialekt#20](https://github.com/tunnel49/dialekt/issues/20), part of
[loom#284](https://github.com/tunnel49/loom/issues/284).

## What Changes

```yaml
values:
  answer:
    means: What comes of trying to lend a thing. The reason is left out unless it was refused.
    fields: {refused: bool, reason: str}
  loans:
    means: The loans that haven't ended, in the order they were made.
    items: loan row
```

- An entry under `values` has a `type`, as today, or `fields` for a map, or `items` for a list.
- A path into such a value is checked before anything runs: `$answer.reasn` is a mistake, and so is `$loans[0].reasn`.
- A block for such a value is checked before anything runs too, so a misspelled column in a table is told.
- What a step gives is checked when it is given. A field that the page doesn't have stops the scenario.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `dialekt`: a page can say what is in a value.

## Limits

- It is built after [dialekt#24](https://github.com/tunnel49/dialekt/issues/24), whose page it adds to.
- Nothing changes for a value with a `type`, or for a specification that is right.
- A field may always be left out or be null. The page can't say that one has to be there.
- A kind stays as it is, and its fields can have such values too.
- Nothing is asked of a module that isn't asked today, and nothing changes over HTTP.
- Plain Rust, small, and no package is added.
