# Say that a list is empty

## Why

A scenario often ends in "nothing": no loan is overdue, no message was sent. Today that is written as
`$result equals []`, which reads like code, and its opposite, `$result doesn't equal []`, is worse. A person says
`$result is empty`.

The first specification that dialekt has to run for real, the one of the sample `lend`, uses this sentence.

Task: [dialekt#19](https://github.com/tunnel49/dialekt/issues/19), part of
[loom#284](https://github.com/tunnel49/loom/issues/284).

## What Changes

```
When the overdue loans on "2026-11-08" are read
Then $result is empty
```

- `data v0` has one more check, `<seq> [is | isn't] empty`.
- **BREAKING**: a vocabulary beside `data v0` can't have a check in the same words, such as `<box> [is | isn't] empty`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `dialekt`: `data v0` can say that a list is empty.

## Limits

- Only for lists. Asked of a null, a text or a map, it is an error or a wrong kind, and never a yes or a no.
- `$x[0]` in an empty list still gives nothing, and a step that needs a value is still an error.
- Plain Rust, small, and no package is added.
