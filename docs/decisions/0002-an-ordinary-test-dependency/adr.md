# dialekt is an ordinary test dependency, in every language

**Decided:** a repository uses dialekt like any other package for its tests. Its own test command runs the
specifications, and nothing is set up or installed first. A language other than Rust gets a thin package with dialekt
inside it as WebAssembly. That compiled file is only on the release tag. The packages and the release aren't built
yet: see [#62](https://github.com/tunnel49/dialekt/issues/62).

**For your Change**
- A repository names dialekt's version in one place. Add no second one that has to follow it.
- What every language needs belongs in the core. A package only passes on questions and answers, and names the tests.
- The core stops with a question and is continued. It never calls out, opens a file or waits.

**Turned down**
- A setup step that writes the test file: it has to be added everywhere a repository is used.
- A git hook that does the setup: a clone doesn't bring its hooks along, so each machine needs one.
- A command around the tests, `dialekt test`: the language's own command then leaves the scenarios out.
- A copy of the test file in each repository: every copy has to follow dialekt.
- The compiled file on `main`: a binary doesn't belong among the source.

**The strongest case against:** each language needs a package that we maintain, and a runtime for WebAssembly in the
tests. One installed program would serve them all.

**Look again when** a language that we need has no good way to run WebAssembly, or a specification runs too slowly in
it.

**Evidence:** 2026-12-29, in small repositories: [evidence.md](evidence.md).
