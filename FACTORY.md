# dialekt

dialekt is a language for executable specifications: a specification is written in it, and that text is what runs
as the test. It knows no domain: the words of a domain come from vocabularies. Its first goal is to run its own
specification.

- `internal/dialekt` is the language. `openspec/specs/` says what it does.
- Go. Run the tests with `go test ./...`, and check with `go vet ./...` and `gofmt -l .`.
- Nothing here depends on the repositories that use dialekt, or names what they are about.
- Tests call the code in-process, never a built binary. A test of a scenario names it in the comment above:
  `// Scenario: <name>`.
- The repo and its logs are public: no secrets or private data.
