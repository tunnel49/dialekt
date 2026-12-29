# Tasks

The test list, from the scenarios of the spec, in the order they will be taken.

## 1. A page is named by its path

- [x] 1.1 Scenario "The vocabulary that these scenarios are written in", with the words for folders and roots
- [x] 1.2 Scenario "A file in the repository, also under another name"
- [x] 1.3 Scenario "Lines that lead to no page"
- [x] 1.4 Scenario "Two pages with the same name"

## 2. The root

- [x] 2.1 Scenario "Where paths begin"

## 3. What the specification doesn't show

Ordinary tests, not written in dialekt.

- [x] 3.1 Without a root, a path is refused with the reason, and a specification without a path runs
- [x] 3.2 A page and its code are compared as before, and the mistake names the page's language
- [x] 3.3 A specification can be checked without the code for its pages
- [x] 3.4 Two modules with code for the same page are refused

## 4. Documentation

- [x] 4.1 The lists under `Uses:` in the Purpose of `dialekt` and of `dialekt-http` name `/languages/data.yaml` and the
      other page by their paths, since OpenSpec takes no Purpose from a change
- [x] 4.2 The Purpose of `dialekt` says that the word of an unknown vocabulary can be its path
- [x] 4.3 `README.md` shows a page named by its path, and code without a page
