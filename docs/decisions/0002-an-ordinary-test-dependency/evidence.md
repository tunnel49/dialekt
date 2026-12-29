# What was tried

All of it on 2026-12-29, as throwaway code, with the same three scenarios each time.

## dialekt as a dependency

| | Go | Deno | Rust |
|---|---|---|---|
| What runs it | `go test` | `deno test` | `cargo test` |
| dialekt comes as | WebAssembly, 0.6 MB | the same file | the library |
| The repository's test file | 26 lines | 10 lines | 25 lines |
| The package | about 210 lines | about 70 lines | the test program of this repository |

- **Go's cache** held, and was renewed after a change in a feature, a language, the code or dialekt's version.
- **Speed in Go:** a quarter of a second more in the first run, then 0.02 to 0.05 seconds in all.
- **Without network** it worked in Go once the packages were fetched.
- **Async code** in Deno is why the core stops with a question. A call out of WebAssembly can't wait for it.
- **Starting over after each answer,** as the trial did, took 5 to 7 seconds for a scenario with 200 calls. So the core
  has to continue where it stopped.
- **The release tag:** Go fetched a version whose commit no branch has, from a local copy of such a repository. A public
  package, [go-sqlite3-wasm](https://github.com/ncruces/go-sqlite3-wasm), has one, and Go's proxy and checksum database
  have it.

## The other ways

- **A setup step** worked in Go and Rust, with a file that git ignores. Without the step, the tests passed and ran no
  scenario.
- **A git hook** after each checkout worked for a clone, a new worktree and another branch. Turning it on for a whole
  machine without side effects needs git 2.54.
- **`dialekt test`** worked in both, and left nothing in the repository.
- **A testbed in a process of its own** made Go's cache wrong: broken code still passed.

## Not tried

A real release, a large repository, and macOS or Windows, for which the Go package was only compiled.
