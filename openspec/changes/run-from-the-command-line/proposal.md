## Why

dialekt can only be used from Rust so far: someone has to write a Rust test that calls it. The repositories that are to
use it first are written in Go and TypeScript. They need one command that runs their specifications against their own
testbed, on a person's machine and in ci, and that says clearly whether all is well.

Starting the testbed is a part of that. When a script starts it beside dialekt, the script has to choose a free port,
guess when the testbed is ready, and end it afterwards, also when something failed. Each of those goes wrong now and
then, and a run that fails now and then can't be trusted. So dialekt does it.

Task: [dialekt#11](https://github.com/tunnel49/dialekt/issues/11), part of
[loom#284](https://github.com/tunnel49/loom/issues/284).

## What Changes

A command, `dialekt`, that runs specifications:

```
dialekt run specs/lamps/spec.md specs/rooms/spec.md -- go run ./testbed
```

It reads the specifications and the pages that they name by path, starts the testbed with the command after `--`, runs
every scenario, and ends the testbed. It prints what stopped a scenario, with the file and the line, and how many
scenarios pass.

| Status | Meaning |
|---|---|
| 0 | every scenario passes |
| 1 | something ran, and a scenario was stopped or the testbed ended badly |
| 2 | nothing ran, and the errors say why |

## Capabilities

### New Capabilities

- `dialekt-command`: how `dialekt` is run from the command line, and what it says.

### Modified Capabilities

None.

## Limits to hold to

- It is a package of its own, `crates/dialekt-command`, which uses `dialekt` and `dialekt-http`. The program is called
  `dialekt`, and holds nothing but a call of the package's `main`, which gets the arguments, the folder to run in, and
  where to write the output and the errors. The tests call that one, and never the built program.
- A testbed's working folder is the one that dialekt is run in. Its standard input is a pipe that stays open until the
  last scenario has ended. dialekt then closes it and waits for the testbed to end, without a time limit, as everywhere
  in dialekt. No signal is sent.
- What a testbed writes to standard error goes straight to dialekt's own, and so does what it prints after its address.
  It has to be read all the time, or a testbed that prints a lot would stand still.
- Mistakes in a specification are found without a testbed, so they are told before it is started. The functions are
  compared when it runs.
- The same testbed runs for all specifications of one command. It answers for every page that one of them names by its
  path. Two different pages with the same name are an error, since their code can't be told apart.
- A testbed that is given is always started, also when no specification needs it.
- Only `data v0` is there without a path.
- The command needs a root even when no specification names a path.
- A reason that comes from the system, such as "No such file or directory", is shown as it is.
- The test of this spec reads `openspec/specs/dialekt-command/spec.md`. The change is archived in the pull request that
  builds it.
- Plain Rust, small, and no package is added.

## Impact

- `crates/dialekt-command`, which comes with this change without any code, and `README.md`.
- In `crates/dialekt`, only what is needed to show a stopped step without the scenario's name before it, and to give the
  pages that a specification names by path.
- The tests can share the testbed for lamps that the tests of `crates/dialekt-http` have.
- Not in this change: a program to download, reading a specification without running it, choosing single scenarios, and
  putting a Task's change into a specification. The word `run` leaves room for others beside it.
