# dialekt is a restricted language on purpose

**Decided:** a slot in a sentence, such as `<lamp>`, stands for one thing, one value or one of some fixed words. No rule
is built from other rules, as in a full grammar: no `character = letter | digit`, no phrases inside phrases and no
repetition. This is about sentences. A value can still hold others, as a list or a map does.

**Why:** no case has needed more. And today's check is simple and exact: it proves for a whole language that every
sentence has one reading, and refuses only a language where one has two.

**For your Change**
- What a valid text looks like is Behaviour, so a scenario shows it: a lamp with an empty label is refused, and why. If
  the grammar refused the label, no scenario could say so.
- If a real case needs phrases built from others, such as a `<period>` that is `<day>` or `from <day> to <day>`,
  try it without recursion first: no phrase contains itself. It can be written out in full, so the check still works.

**Turned down**
- Recursion, for now, though it stays an option. The proof is still possible, with a stricter and more complex check:
  [yacc's](https://spivey.oriel.ox.ac.uk/compilers-x/How_to_use_yacc_to_test_for_ambiguity) accepts only grammars with
  one reading, but refuses some that are fine. An exact check for all context-free grammars
  [can't exist](https://www.cis.upenn.edu/~jean/cis511/Spring04/PCPh04.pdf) (theorem 6.8.2).
- Phrases without recursion, for now: no specification has needed them.

**The strongest case against:** a language that speaks of time needs each sentence twice, for `on <day>` and for
`from <day> to <day>`.

**Look again when** a language repeats its sentences only because a phrase in them differs, or needs a phrase that
contains itself.

**Evidence:** 2026-12-29. The check is in `crates/dialekt/src/clash.rs`. Phrases weren't tried. Slots for fixed words
are designed in [#43](https://github.com/tunnel49/dialekt/pull/43). Until they are built, only `[is | isn't]` exists.
