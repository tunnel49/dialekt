# dialekt is a restricted language on purpose

**Decided:** a slot in a sentence, such as `<lamp>`, stands for one thing, one value or one of some fixed words. No rule
is built from other rules, as in a full grammar: no `character = letter | digit`, no phrases inside phrases and no
repetition. This is about sentences. A value can still hold others, as a list or a map does.

**Why:** with such rules, dialekt could encode any language. That isn't the goal, and isn't why it is based on Gherkin.

**For your Change**
- What a valid text looks like is Behaviour, so a scenario shows it: a lamp with an empty label is refused, and why. If
  the grammar refused the label, no scenario could say so.
- If a real case needs phrases built from others, such as a `<period>` that is `<day>` or `from <day> to <day>`,
  try it without recursion first: no phrase contains itself.

**Turned down**
- Phrases inside phrases, for now: no specification has needed them.
- Recursion, for now. It stays an option, but the check that every sentence has one reading would get more complex, and
  [would refuse some languages that are fine](https://spivey.oriel.ox.ac.uk/compilers-x/How_to_use_yacc_to_test_for_ambiguity).

**The strongest case against:** a language that speaks of time needs each sentence twice, for `on <day>` and for
`from <day> to <day>`.

**Look again when** a language repeats its sentences only because a phrase in them differs.

**Evidence:** 2026-12-29. Phrases weren't tried. Slots for fixed words are designed in
[#43](https://github.com/tunnel49/dialekt/pull/43). Until they are built, only `[is | isn't]` exists.
