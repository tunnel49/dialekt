## Summary

A language can say that a place in a sentence stands for one of some words, such as is and isn't, or red and green. The
function behind the sentence gets which one was written. Before, dialekt knew only a wording and its opposite, and
turned the answer round by itself. Specifications stay as they are.

## Script

**Specification:** The beacon isn't unlit.

**dialekt:** Is that so? You get the beacon, false for "isn't", and false for "unlit".

**Function:** It shines, so yes.

*Somebody writes that a beacon is turned to blue.*

**dialekt:** Blue: unknown word. Red or green belongs here. Nothing has run.

*Somebody writes a second sentence, in which it is turned to red.*

**dialekt:** That can be read in two ways. Nothing has run.

## Decisions

**A name can't stand for a choice.** The word decides which sentence it is, and that is settled before anything runs. A
name such as `$x` gets its value only in the run.

**Two sentences clash when any of their words do.** A sentence with a choice is compared once for each word, so
`it turns <side>` clashes with `it turns left`, and not with `it turns back`.

**dialekt doesn't compare the answers for two words.** True and false in a choice needn't be opposites: some lamps can
be lit while some aren't. A function that mixes them up is found by its own tests.

**One exception: a check that finds a thing.** In `<room> <has> <new lamp>` the function gives all lamps that it finds,
and dialekt looks whether there are any. It has to know itself what "has" and "doesn't have" stand for, so that choice
isn't in the call: `find_lamps(room, lamp)`.

It was tried on the code of dialekt#38. The specifications of `dialekt`, `dialekt-http` and the sample `lend` pass.
