## Summary

A specification can now say where its language is defined, by a path that starts with a slash and counts from the root of
the repository. dialekt opens that file, and finds the code for it by the language's name. So the test hands over only
the code. A name with a version, such as data v zero, still means a language that somebody hands over ready made. The
root is the git root of the folder you are in, unless you give another one. If there is neither, dialekt tells you, and
doesn't guess.

## Script

**You:** The specification uses slash lend slash lending dot yaml. Run it.

**dialekt:** I found the root, and I opened the page. All nine scenarios pass.

*Somebody moves the page to another folder.*

**dialekt:** Line four. Slash lend slash lending dot yaml can't be read: no such file. Nothing has run.

**You:** I unpacked this without git.

**dialekt:** Then there is no git root here, so give me a root path.

## Decisions

1. **What decides is whether the page is handed over with the code.** Then it has a name and a version. If only the code
   is handed over, the page is a file with a path. So `data` needs no rule of its own, and a fork of dialekt uses its
   own data.
2. **The code is found by the language's name, not by the path.** A page can move without a change to the code. The
   price is that two pages with the same name can't be used together, also when one is listed under another name.
3. **No new causes for mistakes.** A path that leads nowhere is an unknown vocabulary, and one in another form is a stray
   line. The reason says the rest: which file, and why it can't be read.
4. **A link that leads out of the root is refused like `..` is.** Otherwise the text of a specification wouldn't tell that
   its language comes from elsewhere.
5. **A page's `version` is no longer required.** A page that is handed over can't be listed without one.
6. **`Uses:` in dialekt's own specifications names its pages by their paths.** They are files in this repository.

## What follows from it

The command that is specified and not built yet, `run-from-the-command-line`, is given a folder with vocabularies. With
paths, it could find them itself. Its change should be looked at again before it is built, and it gets `--root-path`.

It was tried on the code of dialekt#20. All scenarios of this change pass there, and dialekt's own specification passed
with its pages named by their paths. The specification of the sample `lend` passed too, with only the line under `Uses:`
changed. When its page was moved away, dialekt named the file and ran nothing.
