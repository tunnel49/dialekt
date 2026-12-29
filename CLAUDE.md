@FACTORY.md

# Working on dialekt outside the factory

The lines above are all that the factory's own agents get. What follows is for everyone else.

- The code is written by the factory, [Loom](https://github.com/tunnel49/loom). A new package
  is added to `Cargo.toml` by hand first, since the factory's agent can't fetch one.
- Behaviour is changed only through a Task that a person has approved. The Task holds what it changes in
  `dialekt/spec/`, with the marks `+`, `~` and `x`, and its pull request writes that into `dialekt/spec/`. The
  scenarios that it replaces are taken out of `openspec/specs/` in the same pull request, until `openspec/` is gone.
  No new OpenSpec Change is written.
- How dialekt works now: `docs/design.md`. A pull request that changes the design updates it. What is planned stays in
  its issue until it is built.
- Choices and their reasons: `docs/decisions/README.md`. Read the list when you design a Change.
- A merge to `main` with `feat`, `fix`, `perf`, `revert` or a `!` in its title is released at once, and that can't be
  taken back. So the title of a pull request says what its users notice.
- What the language lacks goes on its own backlog: https://github.com/tunnel49/loom/issues/284
- Pull requests: https://github.com/tunnel49/loom/blob/main/docs/conventions.md
