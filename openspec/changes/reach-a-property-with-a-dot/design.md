## Summary

You can now reach into anything that has a name. Dollar trade, dot price, is the price of that trade. It works for a new
thing, for a result, and for a map inside of either, and it goes as deep as the dots do. It replaces the old wording, the
price of dollar trade, so there is one way to say it. That is all there is to it: names with dots between them. If a lamp
has no such property, you are told before anything runs. If a map turns out not to have it, the scenario stops there and
says so.

## Decisions

1. **A property's name has no spaces.** The alternatives are quotes behind the dot, or a second spelling, such as
   `due_day` for `due day`. Quotes are harder to read, and two spellings for one name have to be explained. The keys of a
   map stay free, but one with a space can't be reached with a dot.
2. **What a map holds is known only in the run.** So a misspelled key is told later than any other misspelled word. A
   vocabulary could list the keys of its maps, but it already has a way to do that, which is a kind.
3. **A sentence that gives several values gives a thing of a kind, if its parts are known.** With
   `trade: price <int>, buyer <person>` and `-> <trade>`, `$trade.prise` is told before anything runs. A map is for what
   nobody can list beforehand, such as a manifest. Nothing unpacks a result into several names.
4. **There is no way into a list.** A list is compared as a whole, or the vocabulary has a sentence that finds the one
   thing that is meant.

This was tried before it was written: with it, both specifications run, with the scenarios of this change.
