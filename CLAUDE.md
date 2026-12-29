@FACTORY.md

# Working on dialekt outside the factory

The lines above are all that the factory's own agents get. What follows is for everyone else.

- The code is written by the factory, [Loom](https://github.com/tunnel49/loom), from an OpenSpec Change that is
  on `main`. A new package is added to `Cargo.toml` by hand first, since the factory's agent can't fetch one.
- Behaviour is changed only through an OpenSpec Change (`openspec/changes/`), written as `openspec/config.yaml`
  says.
- Choices and their reasons: `docs/decisions/README.md`. Read the list when you design a Change.
- What the language lacks goes on its own backlog: https://github.com/tunnel49/loom/issues/284
- Pull requests: https://github.com/tunnel49/loom/blob/main/docs/conventions.md
