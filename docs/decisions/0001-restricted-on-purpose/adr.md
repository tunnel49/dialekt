# dialekt is a restricted language on purpose

**Decided:** a slot in a sentence, such as `<lamp>`, stands for one thing, one value or one of some fixed words. No rule
is built from other rules, as in a full grammar: no `character = letter | digit`, no phrases inside phrases and no
repetition. This is about sentences. A value can still hold others, as a list or a map does.

**For your Change**
- What a valid text looks like is Behaviour, so a scenario shows it: a lamp with an empty label is refused, and why. If
  the grammar refused the label, no scenario could say so.
- If a real case needs phrases built from others, such as a `<period>` that is `<day>` or `from <day> to <day>`,
  propose them without recursion: no phrase contains itself, directly or through others.

**Turned down**
- A full grammar: dialekt refuses a language in which a sentence can be read in two ways. For context-free grammars in
  general, [no program can decide that](https://www.cis.upenn.edu/~jean/cis511/Spring04/PCPh04.pdf) (theorem 6.8.2).
  Phrases without recursion can be written out in full, so there the check still works.
- Phrases without recursion today: no specification has needed them.

**The strongest case against:** a language that speaks of time needs each sentence twice, for `on <day>` and for
`from <day> to <day>`.

**Look again when** a language repeats its sentences only because a phrase in them differs.

**Evidence:** 2026-12-29. The check is in `crates/dialekt/src/clash.rs`. Phrases weren't tried. Slots for fixed words are
designed in [#43](https://github.com/tunnel49/dialekt/pull/43). Until they are built, only `[is | isn't]` exists.
