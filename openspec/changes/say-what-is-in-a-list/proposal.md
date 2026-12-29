# Say what is in a list

## Why

On a page, `seq` says that something is a list, and nothing about what is in it. Nobody can tell whether that can be
anything, or was forgotten. And a mistake inside such a list is told late or not at all.

Task: [dialekt#38](https://github.com/tunnel49/dialekt/issues/38), part of
[loom#284](https://github.com/tunnel49/loom/issues/284).

## What Changes

```yaml
values:
  - name: loans
    means: The loans that haven't ended, in the order they were made.
    type: seq(row)
checks:
  - sentence: <list:seq(any)> [is | isn't] empty
    means: It has no element.
    calls: is_empty(list)
```

- A list says what is in it: `seq(row)`, `seq(str)`, or `seq(any)` where it can be anything. OpenTofu writes its types
  like that, as in `list(any)`.
- **BREAKING**: `seq` alone is an unknown type.
- **BREAKING**: `items` goes away, since `type: seq(row)` says the same.
- **BREAKING**: a map is `map(any)`, or a value with `fields`. `map` alone is an unknown type.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `dialekt`: the type of a list says what is in it.

## Limits

- It is built after [dialekt#36](https://github.com/tunnel49/dialekt/issues/36) and before
  [dialekt#26](https://github.com/tunnel49/dialekt/issues/26).
- One level only. A list or a map in a list gets a name under `values`.
- A list of things, such as `seq(lamp)`, isn't there, as before.
- Specifications don't change, and neither does anything over HTTP.
- The change holds only the requirements that have the rules. In the scenarios of other requirements, the pages get the
  new types when it is built, and nothing else in them changes.
