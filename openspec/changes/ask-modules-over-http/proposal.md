## Why

dialekt asks a module five things, and how the module finds the answers is its own decision. A module in Rust is called
directly. But the code that the first real specifications are about is written in Go, and some of it in TypeScript. A
module for it has to be written in that language, so that it can call the code, and dialekt can't call such a module.

HTTP on the same machine is a way in that every language has in its standard library. When the way is specified once,
a module in a new language needs only a small part that knows no domain, and the functions behind the words.

Such a way adds a place where things break: a program that has crashed, an answer cut in half, a page with an error on
it. "A isn't lit" must never pass because of one of those. So most of this specification is about what isn't an answer.

Task: [dialekt#6](https://github.com/tunnel49/dialekt/issues/6), part of
[loom#284](https://github.com/tunnel49/loom/issues/284).

## What Changes

The package `dialekt-http` gives dialekt a module that passes the five questions on to a program, called a testbed. It
is given the testbed's address, and the vocabularies as texts.

## Capabilities

### New Capabilities

- `dialekt-http`: what a testbed is asked over HTTP, and what counts as an answer.

### Modified Capabilities

None.

## What a testbed is asked

| Request | Body | Answer |
|---|---|---|
| `GET /` | none | for each vocabulary, as `lamps v0`, a list of its words |
| `POST /scenario` | none | `scenario`, a text that the testbed chooses, for use in a path |
| `POST /scenario/{scenario}` | `vocabulary`, `new` (a kind), `with` | `thing` |
| the same | `vocabulary`, `do` (a pattern), `args` | `done`, which is true, or `thing` or `value` if the pattern promises one |
| the same | `vocabulary`, `check` (a pattern), `args` | `so`, which is true or false |
| the same | `vocabulary`, `find` (a pattern), `args`, `with` | `things`, a list of all that fit |
| the same | `vocabulary`, `read` (a kind and a property), `of` (a thing) | `value` or `thing` |
| `DELETE /scenario/{scenario}` | none | `done`, which is true |

- Any answer can be `error` instead, a text that says why.
- `with` has a value or a thing for each property that the step gives. `args` has what stands in the pattern's places,
  in their order. Each is `{"value": …}`, `{"thing": …}`, or `{"new": …}` with the properties of a thing that isn't
  there yet. The new thing that a check looks for isn't among `args`: its properties are in `with`.
- `check` and `find` are always the question in its first wording. dialekt turns the answer around for the opposite one,
  so a testbed never knows which was written.
- A thing is a text that the testbed chose, and it only has to be its own within the scenario.

## Limits to hold to

- It is a package of its own, `crates/dialekt-http`, which uses `dialekt`. `dialekt` knows nothing about it or about
  JSON, and a specification can't tell how its module was reached.
- There is one way to make the module: with an address and the texts of the vocabularies. It compares the words first
  and gives either the module or the reason, so nothing can run against words that weren't compared.
- The words are compared as texts, each line of a pattern whole. The types of properties aren't among them. A value of
  the wrong type stops its step.
- The client is written with the standard library, and speaks HTTP/1.0, one connection for each request. So an answer
  never comes in pieces, and nothing is kept between requests. `serde_json` reads and writes the bodies.
- A request is sent in one piece, and one without a body has none. A testbed that answers before it has read the whole
  request may otherwise cut the connection, and the answer is lost now and then.
- An answer whose length differs from its `Content-Length` has broken off. A redirect isn't followed. Settings for a
  proxy aren't read.
- There is no time limit. How long a step may take depends on the domain, and a limit here would make a slow machine
  fail a correct program. The job that runs the specification has one.
- Nothing is asked twice. An action that seemed to fail may have been done.
- The tests start a testbed in the same process, on a port that the system chooses on `127.0.0.1`.
- The test of this spec reads `openspec/specs/dialekt-http/spec.md` when that is there, and otherwise the spec in this
  change's folder, `openspec/changes/ask-modules-over-http/`. The change is archived in the pull request that builds it,
  and the test has to pass before and after that.
- Plain Rust, small, and no package is added.

## Impact

- `crates/dialekt-http`, and nothing outside it but `README.md`. The factory builds it, after dialekt itself.
- `serde_json` comes with this change, since the agent has no network. It brings three packages that weren't there:
  itself, `memchr` and `zmij`.
- Not in this change: a program that runs a specification from the command line, which is the next one, and the parts for
  testbeds in Go and TypeScript, which belong beside the domains that use them.
