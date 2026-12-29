# dialekt is a restricted language on purpose

**Decided:** a slot in a sentence, such as `<lamp>`, stands for one thing, one value or one of some fixed words. No rule
is built from other rules, as in a full grammar: no `character = letter | digit`, no phrases inside phrases and no
repetition. This is about sentences. A value can still hold others, as a list or a map does.

**Why:** dialekt proves for a whole language that every sentence has one reading, before any sentence is written.

**For your Change**
- What a valid text looks like is Behaviour, so a scenario shows it: a lamp with an empty label is refused, and why. If
  the grammar refused the label, no scenario could say so.
- If a real case needs phrases built from others, such as a `<period>` that is `<day>` or `from <day> to <day>`,
  try it without recursion first: no phrase contains itself. It can be written out in full, so the proof still works.

**Turned down**
- Recursion, for now: a recursive grammar can have one reading for each sentence, but for context-free grammars in
  general [no program can prove it](https://www.cis.upenn.edu/~jean/cis511/Spring04/PCPh04.pdf) (theorem 6.8.2). dialekt
  could still refuse a sentence with two readings, but only once somebody has written it. So this stays an option.
- Phrases without recursion, for now: no specification has needed them.

**The strongest case against:** a language that speaks of time needs each sentence twice, for `on <day>` and for
`from <day> to <day>`.

**Look again when** a language repeats its sentences only because a phrase in them differs, or needs a phrase that
contains itself.

**Evidence:** 2026-12-29. The check is in `crates/dialekt/src/clash.rs`. Phrases weren't tried. Slots for fixed words
are designed in [#43](https://github.com/tunnel49/dialekt/pull/43). Until they are built, only `[is | isn't]` exists.
