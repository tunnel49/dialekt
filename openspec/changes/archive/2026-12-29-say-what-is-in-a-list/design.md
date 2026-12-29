## Summary

On the page of a language, a list says what is in it: rows, texts, or anything. A list that doesn't say is refused. The
same goes for a map: it can hold anything, or it is a value with fields. Specifications stay as they are.

## Script

**Reader:** It says that loans are a list of row. And that a list of any is empty, or isn't?

**dialekt:** Yes. The first takes rows only, and the second takes every list.

*Somebody writes only that it is a list.*

**dialekt:** Names, sequence: unknown type. Say what is in it. Nothing has run.

*Somebody lends to a list with a number among the names.*

**dialekt:** Forty: wrong kind. A text belongs here. Nothing has run.

## Decisions

**The word is `seq`, not `list`.** All types are YAML's, and that is its word.

**Such a type always needs a name in a sentence.** `<loans>` is short for `<loans:loans>`, but `seq(any)` can't be the
name of an argument. So it is `<list:seq(any)>`, and `list` stands in the call.

**Two sentences that differ only in what is in the list clash.** `seq(any)` takes every list, so
`<list:seq(str)> is long` and `<list:seq(any)> is long` could both be meant.

**`any` stands only inside.** A place that takes any value is still `<value>`, because two of those in one sentence take
the same type, which `any` doesn't say.

It was tried on the code of dialekt#36. The specifications of `dialekt`, `dialekt-http` and the sample `lend` pass.
