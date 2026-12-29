# dialekt

dialekt is a language for executable specifications: a specification is written in it, and that text is what runs
as the test. It knows no domain: the words of a domain come from vocabularies. Its first goal is to run its own
specification.

- `crates/dialekt` is the language, and `crates/dialekt-http` asks modules in other languages for it.
  `crates/dialekt-embedded` is dialekt as WebAssembly, inside a program in another language, and `go/` is the Go
  package around it. `release/` is the program that releases it from ci. `crates/dialekt-command` is the command
  `dialekt`. `crates/gherkin` reads Gherkin, and knows nothing about dialekt. `dialekt/spec/` says what they do, in
  the languages in `dialekt/dsl/`.
- Rust. Run the tests with `cargo test --workspace`, and check with
  `cargo clippy --workspace --all-targets -- --deny warnings` and `cargo fmt --all --check`.
- The Go package needs the WebAssembly file first: the commands are in `README.md`. Then run `go test ./...` in `go/`.
  In `release/` it runs without it.
- `release/version` has the major and minor of the next version. Raise the minor in a change that adds something for the
  repositories that use dialekt, or breaks something for them. Nothing else notices when it is forgotten. A person
  decides on the major.
- `cargo test --test spec` runs the specifications, with each scenario as a test. With `task_55` behind it, only those
  with the tag `@task_55` run, and with `-- --skip slow`, all but those with `@slow`, which take long.
- Keep the Rust plain and small, and add no package: the code is to be written again in another language one day. What
  a specification or a module sees never depends on Rust.
- Nothing here depends on the repositories that use dialekt, or names what they are about.
- Tests call the code in-process, never a built binary. A test of a scenario names it in the comment above:
  `// Scenario: <name>`.
- The repo and its logs are public: no secrets or private data.
