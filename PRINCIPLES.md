# The principles

This page contains the idea behind the harness. The binding text is in `seed/docs`, and where the
two differ, `seed/docs` wins.

## 1. The code is the documentation, so names convey everything

There are no comments in code, not even doc comments. A name states what a thing is, a type
constrains what it may be, and a test proves what it does. Everything a reader still needs lives in
the README and the book of the crate.

That only works if names are strict, so naming is the first rule, above every other:

- **Every identifier contains a noun.** A value is named for what it is, never for what happened to
  it: `text`, not `written`; `finding_count`, not `found`.
- **Variables are nouns, functions are verbs.** A getter is the one function named for a noun.
- **No abbreviations, no acronyms, no single letters.** `DomainDrivenDesign`, `x_axis`.
- **Every crate has a vocabulary.** A gate refuses any identifier that is not made of terms of the
  crate's `vocabulary.toml`, of those of the crates it depends on, or of the names of its foreign libraries. A new
  word is a decision, and the book of terms is printed from the vocabulary.
- **A list of refused words** (`get`, `handle`, `process`, `util`, `data`-style fillers, `found`,
  `written`, `one`, `other`, `of`, `at` ...) is enforced by a gate.

## 2. Types admit exactly their concept

- No primitive crosses a function boundary as a domain concept. A `bool` with meaning is a
  two-variant enum.
- No tuples, no tuple structs. Named structs everywhere, even with one field.
- Every constructor is `From` or `TryFrom`. Several inputs form one named struct.
- Fields are private; getters, conversions, standard traits and operators are the interface.
- Matches are exhaustive with no `_`. A new variant breaks every `match` that must decide about it.
- A function that can fail is `try_` and returns a `Result`. Only a getter returns an `Option`,
  and it is named `maybe_`.

## 3. Errors are information

Nothing is swallowed: no `let _ =`, no `.ok()`, no `unwrap_or_default()` on a `Result`, no
`2>/dev/null`, no `|| true`. Every subprocess status is checked and its standard error is preserved.

## 4. Deciding and doing are two functions

The domain is pure: it takes values, returns values, reads no clock, no file, no environment, and
has no state between calls. Everything external is a port (a trait the domain declares) and an
adapter fills it. State lives in adapters, and an adapter that owns state is an actor behind a
bounded channel. Every domain type is `Send + Sync`.

## 5. The crate graph is the wall

- Domain driven design is a library of traits. A type implements exactly one `Layer`, so a second
  layer does not compile, and a type that fills a driven port must be an `Adapter`.
- Every family of crates has the same shape: `core` (domain, a crate per concept), `application`
  (one crate, the use cases as commands and queries), `infrastructure` (one crate per technology,
  under a directory named for its port), `presentation` (programs only).
- A crate is named for its path. `crates/x/infrastructure/y/z` is `x_infrastructure_y_z`.
- moon tags every crate with its layer and its family, and the tag relationships refuse every edge
  that points outward. A presentation reaches the application, never the core.
- Nothing re-exports another crate's item. The application translates its core into types of its
  own: an anti-corruption layer at every seam.

## 6. The tree follows the domain

- A file is `lib.rs`, `main.rs` or `mod.rs`. A concept is a directory; a `mod.rs` contains one type.
- Two siblings that share a first word are missing their parent, and a gate says so. The families directly
  under `crates` are exempt.
- No `util`, `common`, `shared`, `helpers`. Those are concepts that were not found.
- A module aims at 500 lines and a function at 25. Both are directions, and a longer one has a reason.

## 7. Only a gate decides whether the tree is green

- `moon ci --downstream deep --include-relations` is the gate, always with both flags. Nothing
  else counts: not one crate, not one test run. Without the flags moon skips the tests of every
  crate a change reaches, so a hook stops a run without them.
- The gates live in a repository of their own, as rules and words in data files and one program that
  reads them. Every project takes it from an input of its flake, and none contains a copy.
- One check judges the tree in seconds, and every crate has its own tasks for its tests and its
  coverage, so the cache reruns only what a change reaches. A gate never runs with `--force`.
- Every project declares its own inputs. No glob reaches into a directory of build output, since moon
  walks every file a glob can match.
- A dev loop runs the program Cargo builds incrementally, never `nix build` of the package.
- Every crate has full region coverage of its production code, measured per crate.
- Unit tests are pure and time-bounded (nextest, 20 seconds). A test that touches a browser, a
  display, a GPU or a real service is an end-to-end test with its own runner.
- Every rule of a gate has a case that breaks it, in the tests of the repository of the gates.
- Commit messages are Conventional Commits, checked by a `commit-msg` hook.

## 8. The documents bind, and none is a diary

Only the files directly in `docs` bind. A design or a plan in a subdirectory is a working note. A
decision of the owner becomes the rule in the document it concerns, without a date, and an agent
never asks what the documents already answer. The roadmap states the finished product, and git has
the history.

## 9. Design for the finished product

No shortcut for a milestone. A port, a structure or an API is designed as if every feature already
existed. A new kind of thing changes no port.

## 10. A fix counts on the real path

A defect gets a failing test first. The fix counts only once it is seen working in the real program
under real conditions, and the owner is never the one who finds out that it does not.
