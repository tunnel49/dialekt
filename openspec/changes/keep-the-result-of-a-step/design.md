## Summary

When a step reads or tries something, its result now has a place in the language. The next step can point at it as
dollar result. If you need it for longer, you end the step with the word as, and a name. Nothing else about a step
changes. A sentence of a domain gets shorter, because it no longer has to say how its result is named. It only says, in
the vocabulary, what kind of result it gives. All of it is checked before anything runs. If you point at a result that
isn't there, or name one that a step doesn't give, you are told at once.

## Decisions

1. **`$result` is a name, not the words "the result".** It then stands wherever a name can, also in
   `the status of $result`, and no sentence of a domain can be mistaken for it.
2. **A step that gives no result leaves the last one.** The alternative is that every step empties the place. Then
   `$result` would have to stand right behind its step, and one more step between them would break a scenario.
3. **The price is that a step in between can change what `$result` is.** When a sentence starts to give a result,
   `$result` further down points at that one. Another type is told before the run, and the same type isn't. So a scenario
   with two results names both, as the examples here do.
4. **A new thing keeps its name in the middle.** `$R gets a lamp $B with watts 60` could become
   `$R gets a lamp with watts 60 as $B`. But `Given a lamp $A` introduces a thing too and gives no result, and there
   would be two ways to name one.
5. **An arrow says what an action gives.** It stands only in vocabularies. A word there would look like a part of the
   sentence.

This was tried before it was written: with it, both specifications run, with the scenarios of this change.
