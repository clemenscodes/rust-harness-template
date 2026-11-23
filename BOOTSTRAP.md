# Bootstrap

The playbook for an agent that starts a new repository from this template. `$TEMPLATE` is this
directory, `$TARGET` the new repository.

`seed/` is a complete repository whose `moon ci --downstream deep --include-relations` and `nix flake check` are green as it is. It
is named Harbor, so it can be built and checked as it is; Phase 1 renames it. It contains every gate,
the dev shell, the building blocks of domain driven design, the repository in memory and the tools
of the vocabulary and the coverage, and no product.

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
2. Rename, outside `crates` only (the tests of the coverage use `harbor` as the name of a fixture
   crate, and keep it):
   - `mv nix/flake/devShells/harbor nix/flake/devShells/anchor`
   - replace `Harbor` with `Anchor` and `harbor` with `anchor` in `CLAUDE.md`,
     `docs/ARCHITECTURE.md`, `docs/OUTPUTS.md`, `docs/ROADMAP.md`, `flake.nix`, `moon.yml`,
     `Cargo.toml`, `nix/flake/default.nix` and both files of `nix/flake/devShells/anchor`
   - replace `REAL_PATH` in `CLAUDE.md` with the real path
   - `grep --recursive --line-number --ignore-case harbor --exclude-dir=crates .` prints only the
     two sample outputs of the commit hook in `docs/GATES.md`, which stay as they were recorded
3. Write the goal into `docs/ROADMAP.md` and the decisions of Phase 0 under "Decided by the owner",
   each with its date.
4. `git init --initial-branch=main`, then `git add --all`. A flake sees only files git knows.
5. `nix develop --command moon ci --downstream deep --include-relations` exits 0. The first run builds the tools and every check, about a
   minute on a warm store and much longer on an empty one, mostly for the patched rustfmt.

## Phase 2: the first product

The worked example is `$TEMPLATE/example/ledger`: five crates that cross all four layers, with
their contexts. Read it before you write a crate. Build the slice of the product the same way, one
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
   `[workspace.dependencies]` of the root `Cargo.toml`, its directory in the list of crates of
   `nix/flake/default.nix`. A program adds `[[bin]]` and takes `layer: 'application'` in its
   `moon.yml`, as `example/ledger/crates/products/ledger/presentation/command_line` shows.
2. **moon**: `moon.yml` with the tags `crate`, the product and its layer, and a `dependsOn` that
   names exactly its path dependencies, a dev-dependency with `scope: 'development'`. The first
   crate of a product adds the product's tag to `.moon/workspace.yml` and to the table of tags in
   `docs/GATES.md`: `'<product>': ['<product>', 'domain_driven_design', 'tool']`.
3. **The context** at `crates/gates/vocabulary/gate/src/domain/contexts/<path of the crate>/mod.rs`,
   with a `mod.rs` for every directory on the way that does not exist yet.
   `tools/write_context_modules.py` writes context modules from a JSON file of terms, as
   `example/ledger/contexts/ledger_terms.json` is one:
   `nix run nixpkgs#python3 -- -I "$TEMPLATE/tools/write_context_modules.py" . terms.json`.
4. **The composition of the contexts**: the first crate of a product adds `mod products;` to
   `contexts/mod.rs`, a function `compose_<product>_context_outcomes` that lists the contexts of the
   product (`example/ledger/contexts/compose_ledger_context_outcomes.rs.txt`), and chains it into
   `compose_context_outcomes`. Every later crate adds its line to that function.
5. **The terms of the gate itself**: every new segment of a module path and every word of the new
   names in the contexts, such as `Products`, the name of the product and
   `Compose <Product> Context Outcomes`, is a term of the context of the gate,
   `contexts/gates/vocabulary/gate/mod.rs`, or the gate fails its own vocabulary.
6. **The book**: `README.md`, `book.toml`, `docs/SUMMARY.md`, a page for every module under `docs`,
   and `docs/UBIQUITOUS_LANGUAGE.md`, printed with `nix run .#vocabulary -- --book`, never by hand.
7. **The outputs**: three rows in `docs/OUTPUTS.md`, `<crate>`, `vocabulary-<crate>` and
   `coverage-<crate>`, each of kind `check`.
8. **Full coverage**, under the rule of `docs/STYLE.md` for `?` and closures.

When terms change, `nix develop --command cargo run --release --locked --package
gates_vocabulary_gate -- --terms crates` lists every term nothing spells, and
`tools/prune_unused_terms.py <that report> .` deletes them.

An agent checks a crate with `cargo nextest run --profile debug -p <crate>`, `cargo fmt`, the book
of the vocabulary and the three quick gates of `CLAUDE.md`. The lead runs `moon ci --downstream deep --include-relations` once at the end.

## Phase 3: prove the gates

1. `nix develop --command moon ci --downstream deep --include-relations` exits 0, and so does `nix flake check --keep-going`.
2. Break every gate once on purpose and keep what it printed. Snapshot the index first
   (`git write-tree`), make the breaking change, `git add --all`, run the one gate, then restore
   with `git read-tree <snapshot>` and `git checkout-index --all --force`. Remove any file the
   change created by its name; never run `git clean`. Replace each sample in "What each gate
   prints when it refuses" of `docs/GATES.md` with the output of your own product.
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
| checks for the browser, for Cargo features and for other targets | the generators `browserChecks`, `featureChecks` and `compilationChecks` of `nix/flake/checks/default.nix`, the check `compilation`, and the tasks `cargo/build/browser`, `cargo/feature/<feature>` and `cargo/compilation/<target>` of the crates that use them |
| static executables for musl | `nix/lib/static_link_environment`, the packages `static_executables`, `memory_functions`, `library_bridge` and `solo`, the root task `cargo/build/static`, `docs/TOOLCHAIN.md` "Static Linux" |
| the one module that may contain `unsafe` | the check `unsafe-code` names it; it is a decision of the owner |
| Python scripts | the check `python`, the rules of Python in `docs/STYLE.md` |

## What the owner decides, and nothing else does

- every name of a directory, a crate and a term of a vocabulary
- every exception to a rule of `docs/STYLE.md`, such as a module that may contain `unsafe`
- the families of the stack and their tag relationships
- a noun that ends in -ing or -ed and joins the nouns of `participle`
- the real path and the performance target

Every decision goes into the binding document it changes, with its date: "(owner, YYYY-MM-DD)".
