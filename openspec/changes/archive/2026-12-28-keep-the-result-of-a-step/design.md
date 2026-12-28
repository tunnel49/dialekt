## Summary

When a step gives something, the language now has a place for it. The next step can point at it as dollar result. If you
need it for longer, you end the step with an arrow and a name. That holds for a value that was read, for the answer to a
try, and for a new lamp. So there is one way to name anything, and it is always at the end. What a new lamp is like
stands in braces, and it is plain YAML, as in every other place. All of it is checked before anything runs. If you point
at a result that isn't there, or name one that a step doesn't give, you are told at once.

## Decisions

1. **The old form is refused, not only discouraged.** Two forms for the same thing would both have
   to be learnt and checked for clashes. Without the old one, dialekt loses a small grammar of its own.
2. **A step that gives no result leaves the last one.** If every step emptied the place, one more step in between would
   break a scenario.
3. **The price is that a step in between can change what `$result` is.** Another type is told before the run, and the same
   type isn't. New things are results too, so this happens more easily now. A scenario with two results names both.
4. **A check leaves `$result` alone,** also one that finds a thing and names it. Otherwise a further check under Then
   could change what the next one is about.
5. **Inside the braces, `$t` without quotes is a name, and a text that holds one is refused.** YAML itself knows no names,
   and would read `{label: the label of $A}` as a text without saying so. A property of another thing can therefore not
   stand in the braces. It is read first, or written out.
6. **In a block, `$t` is a text.** Specifications inside a specification are full of names that mean something else.
7. **A table can't give properties,** since it is a list. It still gives the last value of a sentence.

Dates and times need no quotes, since YAML 1.2 reads them as texts. A label that looks like a number does: `{label: 40}`
is refused where a text belongs, and never turned into one.

This was tried before it was written: with it, both specifications run, with the scenarios of this change.
