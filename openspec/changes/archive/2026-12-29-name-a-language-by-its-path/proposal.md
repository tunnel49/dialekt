# Name a language by its path

## Why

`Uses:` names every language in the same way, such as `lending v0` and `data v0`. Nothing tells a reader that `lending`
is defined in the next file, while `data` comes with dialekt. And a language in the same repository has to have a version,
although it always changes in the same commit as the specifications that use it.

Task: [dialekt#26](https://github.com/tunnel49/dialekt/issues/26), part of
[loom#284](https://github.com/tunnel49/loom/issues/284).

## What Changes

```
Uses:
  data v0
  /lend/lending.yaml
```

- A page in the same repository is named by its path from the root. dialekt opens that file itself, so the page that a
  reader opens is always the one that is used.
- The code behind such a page is handed over without the page, under the page's `language`.
- The page needs no `version`.
- The root is the one that dialekt is given, its `root-path`. Without one it is the git root of the folder where dialekt
  starts.
- A name and a version still mean a vocabulary that is handed over with its page. `data v0` is one: it is the data of
  the dialekt that runs, and not an address.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `dialekt`: a list of vocabularies can have paths.

## Limits

- It is built after [dialekt#20](https://github.com/tunnel49/dialekt/issues/20), since the scenarios use a result with
  fields.
- No specification has to change. `lamps v0` in dialekt's own examples stays, since the test hands those over with their
  pages.
- A path has one form. One that counts from the specification is refused, and so is one with `..` in it.
- Nothing is fetched, and no organisation or repository is named anywhere. Pages of other repositories come later, and
  their addresses don't look like these paths.
- Nothing changes over HTTP: a testbed is still connected with the pages that it answers for.
- Plain Rust, small, and no package is added.
