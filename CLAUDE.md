@FACTORY.md

# Working on dialekt outside the factory

The lines above are all that the factory's own agents get. What follows is for everyone else.

- The code is written by the factory, [Loom](https://github.com/tunnel49/loom). A new package
  is added to `Cargo.toml` by hand first, since the factory's agent can't fetch one.
- Behaviour is changed only through a Task that a person has approved. The Task holds what it changes in
  `dialekt/spec/`, with the marks `+`, `~` and `x`, and its pull request writes that into `dialekt/spec/`. `openspec/`
  is frozen: nothing in it is changed, and no new OpenSpec Change is written.
- How dialekt works now: `docs/design.md`. A pull request that changes the design updates it. What is planned stays in
  its issue until it is built.
- Choices and their reasons: `docs/decisions/README.md`. Read the list when you design a Change.
- The title of a pull request gives the version, and a release can't be taken back. `feat`, `revert` or a `!` gives the
  next minor, `fix` or `perf` the next patch, and anything else none. So a change that breaks something for the
  repositories that use dialekt has a `!`, a refactoring too. The check `what-it-releases` says what a merge releases.
- What the language lacks goes on its own backlog: https://github.com/tunnel49/loom/issues/284
- Pull requests: https://github.com/tunnel49/loom/blob/main/docs/conventions.md
