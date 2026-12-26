# Bootstrap

The playbook for an agent that starts a new repository from this template. `$TEMPLATE` is this
directory, `$TARGET` the new repository.

`seed/` is a complete repository whose `moon ci --downstream deep --include-relations` and `nix flake check` are green as it is. It
is named Harbor, so it can be built and checked as it is; Phase 1 renames it. It contains the dev
shell, the checks and the binding documents, and no product. What every project shares is linked
through Cargo and never copied: the gates from `rust-harness-gates`, and the building blocks of domain
driven design with the repository in memory from `ddd`.

## Phase 0: read and gather

1. Read `README.md`, `PRINCIPLES.md` and this file, then `seed/CLAUDE.md` and every file directly in
   `seed/docs`. From Phase 1 on they are the binding documents of `$TARGET`.
2. Gather from the owner, and from nothing else: the name of the project (`Anchor`, snake case
   `anchor`), the first product in snake case, the real path, and every target beyond
   `x86_64-unknown-linux-gnu`.
3. Propose the names of the crates of the first slice. Every name of a directory, a crate and a term
   is approved before it is created (`docs/STYLE.md`, "The tree follows the domain").

## Phase 1: the seed under its own name

1. Copy `$TEMPLATE/seed/` to `$TARGET`, with its hidden files (`cp --archive seed/. "$TARGET"`).
2. Rename:
   - `mv nix/flake/devShells/harbor nix/flake/devShells/anchor`
   - replace `Harbor` with `Anchor` and `harbor` with `anchor` in `CLAUDE.md`,
     `docs/ARCHITECTURE.md`, `docs/OUTPUTS.md`, `docs/ROADMAP.md`, `flake.nix`, `moon.yml`,
     `Cargo.toml`, `nix/flake/default.nix` and both files of `nix/flake/devShells/anchor`
   - replace `REAL_PATH` in `CLAUDE.md` with the real path
   - `grep --recursive --line-number --ignore-case harbor .` prints nothing
3. Write the goal into `docs/ROADMAP.md` and the decisions of Phase 0 under "Decided by the owner",
   each with its date.
4. `git init --initial-branch=main`, then `git add --all`. A flake sees only files git knows.
5. `nix develop --command moon ci --downstream deep --include-relations` exits 0. The first run builds the gates and the patched rustfmt, about a
   minute on a warm store and much longer on an empty one.

## Phase 2: the first product

The worked example is `$TEMPLATE/example/ledger`: five crates that cross all four layers, with
their vocabularies. Read it before you write a crate. Build the slice of the product the same way, one
crate at a time, starting from `$TEMPLATE/crate_scaffold`:

```
crates/products/<product>/core/<concept>          domain, a crate for every concept
crates/products/<product>/application             application, one crate of the use cases
crates/products/<product>/adapter/<port>/<tool>   infrastructure, a crate for every tool
crates/products/<product>/presentation/<program>  presentation, programs only
```

The slice is one value object, one aggregate, one command with its handler in the application, one
driven port of the application, its adapter over the generic repository in memory
(`stack_domain_driven_design_adapter_repository_memory`), and one program that runs the command.
Design each of them for the finished product, never for the slice.

Every crate costs all of the following, and a gate refuses the crate where one is missing:

1. **The crate**: `Cargo.toml` from the scaffold, its path in `members` and in
   `[workspace.dependencies]` of the root `Cargo.toml`. A program adds `[[bin]]` and takes
   `layer: 'application'` in its `moon.yml`, as
   `example/ledger/crates/products/ledger/presentation/command_line` shows.
2. **moon**: `moon.yml` with the tags `crate`, the product and its layer, and a `dependsOn` that
   names exactly its path dependencies, a dev-dependency with `scope: 'development'`. A linked crate
   is no project of moon and is not named. The first crate of a product adds the product's tag to
   `.moon/workspace.yml` and to the table of tags in `docs/GATES.md`: `'<product>': ['<product>']`.
3. **The terms** in `vocabulary.toml`, one line each, `"Term" = "What it means."`. The terms of the
   crates it depends on, `ddd` included, are already its own.
4. **The book**: `README.md`, `book.toml`, `docs/SUMMARY.md`, a page for every module under `docs`,
   and `docs/UBIQUITOUS_LANGUAGE.md`, printed with `gates book`, never by hand.
5. **Full coverage**, under the rule of `docs/STYLE.md` for `?` and closures.

An agent checks a crate with `cargo nextest run --profile debug -p <crate>`, `cargo fmt`, `gates book`
and `gates check`. The lead runs `moon ci --downstream deep --include-relations` once at the end.

## Phase 3: prove the gates

1. `nix develop --command moon ci --downstream deep --include-relations` exits 0, and so does `nix flake check --keep-going`.
2. Break one name, one test and one region on purpose, and see `gates check`, `cargo nextest run` and
   `gates coverage <crate>` refuse them. Every rule has a case of its own in the tests of
   `rust-harness-gates`, so no project proves them again.
3. Prove the commit hook with a message it refuses: `git commit --message "start"`.
4. Hand the first commit to the owner: `feat: start <project> with its harness`. The owner may sign
   commits with a hardware key, and the hook refuses a trailer, so the message has none. The
   hook is installed through `git config hook.<name>.event`, which needs git 2.54 or newer.
5. `.github/workflows/ci.yml` runs `moon ci --downstream deep --include-relations` on a self-hosted runner with `fetch-depth: 0` and the
   cache of moon. Registering the runner is the owner's.

## What the seed leaves out

Lift these from `~/.local/src/duskrequiem` only when the product needs them:

| What | Where it lives there |
|---|---|
| checks for the browser and for Cargo features, and the coverage of a crate that builds for the browser alone | the generators `browserChecks` and `featureChecks` of `nix/flake/checks/default.nix`, the attribute `coverageCheck`, and the tasks `cargo/build/browser` and `cargo/feature/<feature>` of the crates that use them |
| static executables for musl | `nix/lib/static_link_environment`, the packages `static_executables`, `memory_functions`, `library_bridge` and `solo`, the root task `cargo/build/static`, `docs/TOOLCHAIN.md` "Static Linux" |
| the one module that may contain `unsafe` | `admissions` in `gates/setting.toml` names it; it is a decision of the owner |
| Python scripts | the check `python`, the rules of Python in `docs/STYLE.md` |

## What the owner decides, and nothing else does

- every name of a directory, a crate and a term of a vocabulary
- every exception to a rule of `docs/STYLE.md`, such as a module that may contain `unsafe`
- the families of the stack and their tag relationships
- every entry of `gates/setting.toml`, such as a noun that ends in -ing or -ed
- the real path and the performance target

Every decision goes into the binding document it changes, with its date: "(owner, YYYY-MM-DD)".
