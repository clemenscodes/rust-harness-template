# The gates

Every gate is a task of moon, and `moon ci --downstream deep --include-relations` is the gate of the
tree. Only its exit code says whether the tree is green: no single crate, no single gate and no run
of tests replaces it. It runs locally in the dev shell and on every push to `main` and every
pull request through `.github/workflows/ci.yml`:

```
nix develop --command moon ci --downstream deep --include-relations
```

The gate is this command with both flags and nothing less. Every page names it with both flags, and
the hook `.claude/hooks/moon-ci-relation-rule.sh` stops a run without them, because without them
the gate passes without the tests of the crates a change reaches.

The gate runs a task only where a changed file affects it. A task is affected by a file its own
inputs name, and through its relations: a task whose dependency is affected is affected as well,
and so on to every task that depends on it, however deep. moon follows the relations only with
`--downstream deep`, since without that flag it stops at the direct dependents, and only with
`--include-relations`, since moon without it ignores every task an affected dependency marks. The
flag is no variable of the dev shell: `MOON_INCLUDE_RELATIONS` would reach every `moon run` as
well, and `moon run` stops with an error on it without `--affected`. A change of the sources of one
crate thus runs the tests of that crate and of every crate that depends on it, and the cache decides
which of them has to work again: a task whose hash is unchanged returns its cached result, and the
hash reaches every crate it depends on through `deps` with the cache strategy `hash`. A task whose
inputs are empty is never affected by a file, only through its relations. The gate compares a
revision with its base, which takes the whole history, so the workflow checks out with
`fetch-depth: 0`.

A gate of Nix is a check of the flake, built over a copy of the tree, so `nix flake check` runs the
same gates.

## How a crate is gated

Every crate is a project of moon with a `moon.yml` that names it, tags it `crate`, the tag of its
family and the tag of its layer, and declares the crates it depends on in `dependsOn`. It inherits
its gates from `.moon/tasks/crate.yml`:

| Task | What it does |
|---|---|
| `sources` | lists what compiling the crate reads, `Cargo.toml`, `build.rs` and `src`, and reaches the `sources` of its production dependencies |
| `documents` | lists everything else of the crate, its README, `book.toml`, `docs`, `moon.yml`, `nix`, `tests` and `assets`, for the gates of the root |
| `cargo/build/crate`, `cargo/crate` | build with the profile `release` and run the tests through nextest, in `target/moon/crate` |
| `cargo/vocabulary` | runs `tool_vocabulary` over the crate's sources |
| `cargo/coverage/report`, `cargo/coverage` | measure region coverage with `tool_coverage` into `target/moon/coverage/<crate>.json` and judge it |
| `ci` | the three above, in `moon ci --downstream deep --include-relations` |
| `nix/build/crate`, `nix/build/vocabulary`, `nix/build/coverage` | the same gates pure, over a copy of the tree, outside `moon ci --downstream deep --include-relations`; `<crate>:pure` runs them |

A task lists only the files of its own project as its inputs, and every one of them it reads, so the
CI never does any work twice: every task that compiles a crate lists its `Cargo.toml`, `*.rs` and
`src`, and every task that builds, runs or judges its tests adds its `tests`. Everything else reaches the hash of a task through `deps` with the cache
strategy `hash`: the `sources` of every crate it depends on, `workspace:toolchain`,
`workspace:cargo_setting` and `workspace:flake`. A project reads no file of another project; a crate
tests against fixtures of its own.

Every project declares its own inputs, and the root `moon.yml` names no path of a project. Every crate
inherits the task `sources`, its code, and the task `documents`, everything else of it: the README,
`book.toml`, `docs`, `moon.yml`, `nix`, `tests` and `assets`. A gate of the root lists only paths of
the root, such as `flake.nix`, `nix` and `docs`, and depends with the cache strategy `hash` on
`#crate:sources` for the code of every crate and on `#crate:documents` for the rest, so a change of a
crate reaches exactly the gates that read it, and the gate `pipeline` refuses a gate whose task
neither lists nor depends on a path it reads. A project beside the crates, such as a package of
foreign code, names its own `sources` and `documents` in its own `moon.yml`, as the tracked entries
of its directory and never as `**/*` of the directory: a glob over a directory with build output
walks every file of that output whenever moon hashes, and the hashing of the cache then takes
seconds. A task that drives a program of the workspace depends on the task `cargo/build/crate` of
that crate and runs `target/moon/crate/release/<program>`, which Cargo builds incrementally, never
`nix build` of the package, which builds every crate again on every change. A task names the
environment of its command in its `env`, never inline in the command.

The environment the tests of a crate need is set in the `env` of its tasks in its `moon.yml`, and is
the environment its `nix/default.nix` names in its attribute `check`. An end-to-end crate names
`endToEnd = true` there, is left out by the `default-filter` of `.config/nextest.toml`, and runs
under the runner its check names.

A crate built without the standard library, tagged `nostd`, names `cargo/compilation/web_assembly`
in its own `moon.yml` and in its `ci`, which runs `cargo check --release --locked --target
wasm32v1-none --package <crate>` with the target directory `target/moon/compilation`, and
`nix/build/compilation/web_assembly` in its `pure`, which builds the check
`compilation-web_assembly-<crate>` that the attribute `compilationTargets` of its `nix/default.nix`
names. A check links nothing.

## The commit message

The message of a commit is judged when the commit is made, by the hook `commit-msg`. The dev shell
installs the package `commit_gate` as that hook. It refuses a subject that is no Conventional Commit
of the types `build`, `chore`, `ci`, `docs`, `feat`, `fix`, `perf`, `refactor`, `revert`, `style`
and `test`, a message that has a trailer, and a message that contains a word
`nix/flake/checks/word/refused_forms.txt` lists.

## The tags

Every crate has the tag of its layer, which the check `layer` derives from its path:

| Tag | Crates |
|---|---|
| `domain` | every crate under a `core` |
| `application` | every crate named `application` |
| `infrastructure` | every crate under an `adapter` |
| `presentation` | every crate under a `presentation` |

and the tag of its family:

| Tag | Crates |
|---|---|
| `domain_driven_design` | every crate under `crates/stack/domain_driven_design` |
| `tool` | every crate under `crates/gates` |
| the name of a product | every crate under `crates/products/<product>`, one tag for every product |
| `nostd` | every crate built without the standard library, `stack_domain_driven_design_core` among them |

`.moon/workspace.yml` admits for a crate of each tag only the dependencies tagged as follows, and
moon refuses to build its graph where a dependency breaks that. A dependency with the same tag is
always admitted, and `domain_driven_design` and `tool` are admitted everywhere, but by `nostd`, which
admits `tool` and nothing else of them:

| A crate tagged | may depend only on a crate tagged |
|---|---|
| `domain` | `domain` |
| `application` | `application`, `domain` |
| `infrastructure` | `infrastructure`, `application`, `domain` |
| `presentation` | `presentation`, `application`, `infrastructure` |
| a product | the product itself and the families of the stack it composes |
| `nostd` | `nostd`, so a crate built without the standard library never reaches a crate built with it |

A family of the stack never admits the tag of a product. The dependencies of the scopes
`development` and `build` count as well, so a test of the domain names no adapter.

## What each gate refuses

| Task | What it refuses |
|---|---|
| `nix/build/format` | a Nix file that `nixfmt` would change |
| `nix/build/statix` | a Nix file on which a lint of statix fires |
| `nix/build/deadnix` | a binding, an argument or a pattern of Nix that nothing reads |
| `nix/build/comment` | a comment in Nix, shell or Rust, the shebang excepted, test modules included |
| `nix/build/unsafe-code` | `unsafe` outside the one module the owner admits, the lint `unsafe_code` set in any manifest but that crate's, and a workspace manifest that does not forbid it |
| `nix/build/rustfmt` | a source that `cargo fmt --all --check` would change |
| `nix/build/shell` | a shell script shellcheck refuses |
| `<crate>:cargo/crate` | a crate that does not build, and a test of it that fails |
| `<crate>:cargo/vocabulary` | an identifier not made, without a gap, of whole terms of its languages: its own context, the contexts of its path dependencies, the foreign languages its manifest names, and Rust; a comment; a test attribute anywhere but in front of the test module at the bottom; an identifier with digits or letters outside ASCII. A name the code declares, a binding, a field or an item, passes only on the terms of the contexts; a name a foreign language lists may be used but not declared again, so a parameter `runtime` needs the term `Runtime` |
| `<crate>:cargo/coverage` | a region of production code that no test reaches; `src/main.rs` and the test module are not judged. Only the regions under the `src` of the crate count: the measurement hands `llvm-cov export` that directory, and where none of its sources contains a region, `llvm-cov` exports every file the tests reach instead, so the measurement then writes the empty report |
| `<crate>:cargo/compilation/<target>` | for a crate whose `nix/default.nix` names the attribute `compilationTargets`, such as `stack_domain_driven_design_core` for `web_assembly`, a crate that does not compile for that target, checked through `cargo check` without linking |
| `nix/build/ubiquitous-language` | a book `docs/UBIQUITOUS_LANGUAGE.md` that differs from what the vocabulary prints, a crate with a context and no book, a context that names no crate |
| `nix/build/participle` | a term whose head, its last word, is a participle, the nouns of its list excepted; a noun of a product that ends in -ing or -ed, such as `Posting`, joins that list with a dated decision of the owner |
| `nix/build/unused-term` | a term no package name and no identifier of production code spells |
| `nix/build/sibling` | two sibling directories, crates or modules whose names begin with the same word |
| `nix/build/verb` | a function named for a thing whose body is no getter |
| `nix/build/word` | in every file of the tree, a text or a name that contains a word `nix/flake/checks/word/refused_forms.txt` lists, and in Rust, Nix and shell a name, the names of tests included, that contains a word `docs/STYLE.md` refuses |
| `nix/build/error` | a type named `Error`, `use crate::Error`, a text field such as `reason` in an error, an opaque `Box<dyn Error>`, a text made from an error and stored (owner, 2026-12-25) |
| `nix/build/signature` | an `as` cast outside `From` or `TryFrom`, a function that returns a `Result` and is not named `try_`, a numeric literal with a suffix or underscores, lower-case hexadecimal |
| `nix/build/interface` | a glob import, a `pub use` past its own child, a `pub use` of another crate's item, a second publication of what a child published |
| `nix/build/test` | a source that starts a program in a crate that is not end-to-end, a unit-tested source that names a library behind infrastructure, an end-to-end crate nextest's default filter leaves in, a file under `tests` outside `tests/assets`, a decision inside a `src/main.rs` |
| `nix/build/layer` | a type whose `type Layer` is not the layer its path gives, and a production dependency that points outward |
| `nix/build/adapter` | a production dependency on an adapter from a crate that is neither an adapter nor a program |
| `nix/build/dependencies` | a member of the workspace that is no crate, a crate that is no member, a crate without a `moon.yml`, a `dependsOn` that does not name exactly the path dependencies of its `Cargo.toml` with their scope |
| `nix/build/crate-name` | a package name or a moon `id` that is not the path under `crates` with `/` replaced by `_` |
| `nix/build/pipeline` | a check of the flake no task builds, a task that names a check the flake does not have, a root task missing from the root `ci`, a gate whose task does not list a path the gate reads |
| `nix/build/outputs` | an output of the flake `docs/OUTPUTS.md` does not state, and a row of an output that is gone |
| `nix/build/book` | a book that does not build or draws a warning, a page its summary names that does not exist, a page its summary leaves out or names twice |

## What each gate prints when it refuses

Every gate has failed once on purpose, on a throwaway change that was taken back at once, and its
output is recorded here, so a reader knows a refusal on sight. The outputs below were recorded on the
example product `ledger` of the harness template, so their paths name its crates. Add a section
for every gate when it is wired.

### `nix/build/format`

Broken by `nix/probe/default.nix` containing `probe   =   1;`.

```
ERRO file has changed path=nix/probe/default.nix prev_size=21 prev_mod_time="1970-01-01 00:00:01 +0000 UTC" current_size=17 current_mod_time="2026-11-17 13:59:36 +0000 UTC"
traversed 756 files
emitted 77 files for processing
formatted 77 files (1 changed) in 927ms
Error: unexpected changes detected, --fail-on-change is enabled
```

### `nix/build/statix`

Broken by `nix/probe/default.nix` containing `{ probe }: { probe = probe; }`.

```
[03] Warning: Assignment instead of inherit
   ╭─[ ./nix/probe/default.nix:3:3 ]
   │
 3 │   probe = probe;
   │   ───────┬──────
   │          ╰──────── This assignment is better written with inherit
───╯
```

### `nix/build/deadnix`

Broken by `nix/probe/default.nix` containing `{ probe, rest }: probe`.

```
Warning: Unused declarations were found.
   ╭─[./nix/probe/default.nix:1:10]
 1 │{ probe, rest }:
   │           ╰── Unused lambda pattern: rest
```

### `nix/build/comment`

Broken by `nix/probe/default.nix` containing `# probe`.

```
./nix/probe/default.nix:1:# probe
the lines above are comments, and code must not contain comments.
```

### `nix/build/unsafe-code`

Broken by a function with `unsafe {}` in `products_ledger_core_amount`.

```
crates/products/ledger/core/amount/src/lib.rs:87:    unsafe {}
the lines above use unsafe, and no module of this repository may.
```

### `nix/build/ubiquitous-language`

Broken by a line added by hand to the book of terms of `products_ledger_core_amount`.

```
[UBIQUITOUS] `crates/products/ledger/core/amount/docs/UBIQUITOUS_LANGUAGE.md` does not match the vocabulary it is printed from.
--- crates/products/ledger/core/amount/docs/UBIQUITOUS_LANGUAGE.md.original        2026-11-17 13:59:49.834251172 +0000
+++ crates/products/ledger/core/amount/docs/UBIQUITOUS_LANGUAGE.md 2026-11-17 13:59:49.849251093 +0000
@@ -8,5 +8,3 @@
 | Products Ledger Core Amount | The crate products_ledger_core_amount, the amount of money a ledger counts. |
 | Sum | The amount two amounts add up to. |
 | Text | The text a value reads as, such as the text of the name of an account. |
-
-A line nobody printed.
[UBIQUITOUS] a book contains exactly what the vocabulary states, and nothing else.
[UBIQUITOUS] run `nix run .#vocabulary -- --book` to print them all again.
```

### `nix/build/participle`

Broken by the term `Amount Rounded` in the context of `products_ledger_core_amount`.

```
[PARTICIPLE] a vocabulary has a term that is a participle.
[PARTICIPLE] every identifier of a crate is built from the terms of its context.
[PARTICIPLE] a participle admitted here would be a legal name in that crate from then on.
[PARTICIPLE] only the last word of a term is checked, because it is the head of the term.
[PARTICIPLE] if the head really is a noun, add it to the nouns of this gate.
Rounded
```

### `nix/build/sibling`

Broken by a directory `crates/products/ledger/core/amount_limit` beside `amount`.

```
[SIBLING] two siblings whose names begin with the same word miss the parent that word names, as docs/STYLE.md states in "Files and modules".
[SIBLING] crates/products/ledger/core: `amount` and `amount_limit` share `amount`; make them `amount/...`.
[SIBLING] 1 pairs of siblings share their first word.
```

### `nix/build/verb`

Broken by a function `amount_sum` that computes a sum.

```
[VERB] crates/products/ledger/core/amount/src/lib.rs:18: `fn amount_sum` is named for a thing, but it is not a getter.
[VERB] `amount` is the thing `amount` in the book of its crate: A signed sum of money in the minor units of its currency; a negative amount is a withdrawal.
[VERB] a function is named for what it does.
[VERB] only a getter, whose body is one line or a `match self` whose arms are values, is named for the thing it returns.
[VERB] each function above computes something, so its name needs a verb.
[VERB] put the verb in front of the thing, such as `lex_`, `parse_`, `resolve_`, `count_`, `decode_`, `compare_` or `compose_`.
[VERB] define the verb in the context of the crate under `crates/gates/vocabulary/gate/src/domain/contexts`.
[VERB] see "Variables are nouns, functions are verbs" in `docs/STYLE.md`.
```

### `nix/build/unused-term`

Broken by the term `Addend Limit`, which no code spells.

```
[VOCABULARY] tool_vocabulary checks the terms of every context against every source under `crates`.
[LANGUAGE] `crates/products/ledger/core/amount` defines the term `Addend Limit`, but no package name and no identifier in production code uses it.
```

### `nix/build/rustfmt`

Broken by `Self {minor_unit_count}` without its spaces.

```
 }
Diff in /build/rustfmt/crates/products/ledger/core/amount/src/lib.rs:31:
     fn add(self, addend: Self) -> Self::Output {
         let minor_unit_count = self.minor_unit_count + addend.minor_unit_count;
-        Self {minor_unit_count}
+        Self { minor_unit_count }
     }
 }
```

### `nix/build/word`

Broken by a value named `found`.

```
[WORD] word reads every word of every file, and the names of every source under `crates`, of every manifest, of the Nix and of the shell.
[WORD] ./crates/products/ledger/core/amount/src/lib.rs:33:13: `found` contains a word that names nothing. State what the value is.
[WORD] 1 names contain a word this repository does not admit, as docs/STYLE.md states.
```

### `nix/build/signature`

Broken by a function `amount_limit` that returns a `Result` and the number `1_000`.

```
[SIGNATURE] signature reads the production code of every source under `crates`.
[SIGNATURE] ./crates/products/ledger/core/amount/src/lib.rs:18:12: `fn amount_limit` returns a Result and does not state so. Name it try_ and the caller reads the failure before the body.
[SIGNATURE] ./crates/products/ledger/core/amount/src/lib.rs:19:26: the number `1_000` is broken up by underscores. A number is one number.
[SIGNATURE] 2 signatures and numbers break a rule of docs/STYLE.md.
```

### `nix/build/error`

Broken by `pub enum Error { Absence }` in `products_ledger_core_amount`.

```
[ERROR] error reads the production code of every source under `crates`.
[ERROR] ./crates/products/ledger/core/amount/src/lib.rs:3: the type `Error` belongs to no concept. Name it for the concept that fails, as docs/STYLE.md states.
[ERROR] 1 findings break the rules of errors of docs/STYLE.md (owner, 2026-12-25): every concept owns its error, and an error wraps the concrete error of a port as a typed field, never as a text.
```

### `nix/build/interface`

Broken by `pub use stack_domain_driven_design_core::value_object::ValueObject;` in `products_ledger_core_amount`.

```
[INTERFACE] interface reads the production code of every source under `crates`.
[INTERFACE] ./crates/products/ledger/core/amount/src/lib.rs:1:5: `stack_domain_driven_design_core::value_object::ValueObject` reaches past the own child of this module.
[INTERFACE] 1 imports break the interface of a layer: a layer publishes its own children once, passes on nothing another crate or module contains, and no import is a glob.
```

### `nix/build/test`

Broken by a file `tests/probe.rs` in `products_ledger_core_amount`.

```
[TEST] a test lives inline in the source it proves, and the directory `tests` contains only `tests/assets`.
./crates/products/ledger/core/amount/tests/probe.rs
[TEST] test reads the production code of 3 programs.
```

### `nix/build/layer`

Broken by `type Layer = ApplicationLayer;` on `Amount`, a type of a `core`.

```
[LAYER] layer reads the production code of every source under `crates` and every manifest.
[LAYER] ./crates/products/ledger/core/amount/src/lib.rs:12:34: `ApplicationLayer` is no layer of this path, whose layer is DomainLayer.
[LAYER] 1 types name a layer their path does not give them.
```

### `nix/build/adapter`

Broken by `products_ledger_core_account` depending on `stack_domain_driven_design_adapter_repository_memory`.

```
[ADAPTER] 10 crates are adapters, as every type of them names the layer of the infrastructure.
[ADAPTER] crates/products/ledger/core/account/Cargo.toml reaches the adapter crates/stack/domain_driven_design/adapter/repository/memory, and only the `main` that composes a program may name one.
[ADAPTER] 1 crates reach an adapter. Name the port instead, and let the program compose the adapter.
```

### `nix/build/dependencies`

Broken by the dependsOn of `products_ledger_core_account` without `products_ledger_core_amount`.

```
[DEPENDENCIES] the dependsOn of crates/products/ledger/core/account/moon.yml is not what its Cargo.toml names.
1d0
< products_ledger_core_amount     production
[DEPENDENCIES] a line marked < is a crate the Cargo.toml names that the dependsOn leaves out, so moon knows nothing of that edge: neither its cache nor the constraints of .moon/workspace.yml see it.
[DEPENDENCIES] a line marked > is a crate the dependsOn names that the Cargo.toml never names.
```

### `nix/build/crate-name`

Broken by the moon `id` of `products_ledger_core_account` set to `ledger_account`.

```
[CRATE-NAME] the project of moon of crates/products/ledger/core/account is ledger_account, and its path names it products_ledger_core_account.
```

### `nix/build/pipeline`

Broken by `nix/build/shell` taken out of the root `ci`.

```
[PIPELINE] the task `nix/build/shell` of moon.yml is not in its `ci`, so that task never reaches it.
```

### `nix/build/outputs`

Broken by the row of `coverage-products_ledger_core_account` taken out of `docs/OUTPUTS.md`.

```
37d36
< coverage-products_ledger_core_account check
[OUTPUTS] the flake and docs/OUTPUTS.md do not agree.
[OUTPUTS] a line marked < is an output nobody recorded, a line marked > a row of an output that is gone.
```

### `nix/build/book`

Broken by the page of the name taken out of the summary of `products_ledger_core_account`.

```
[BOOK] mdbook reads 36 books.
3a4
> ./crates/products/ledger/core/account/docs/name/README.md
[BOOK] ./crates/products/ledger/core/account leaves a page out of its summary, or names one twice.
```

### `nix/build/shell`

Broken by a script `.claude/hooks/probe.sh` containing `echo $1`.

```
In ./.claude/hooks/probe.sh line 2:
echo $1
     ^-- SC2086 (info): Double quote to prevent globbing and word splitting.
Did you mean:
echo "$1"
For more information:
  https://www.shellcheck.net/wiki/SC2086 -- Double quote to prevent globbing ...
[SHELL] shellcheck read 4 scripts and turned 1 of them away, as it states above.
```

### `<crate>:cargo/crate`

Broken by a test of `products_ledger_core_amount` that expects 999.

```
thread 'tests::two_amounts_add_up_to_the_sum_of_their_minor_units' (644545) panicked at crates/products/ledger/core/amount/src/lib.rs:64:9:
assertion `left == right` failed
left: Amount { minor_unit_count: 1000 }
right: Amount { minor_unit_count: 999 }
thread 'tests::two_amounts_add_up_to_the_sum_of_their_minor_units' (644545) panicked at crates/products/ledger/core/amount/src/lib.rs:64:9:
assertion `left == right` failed
left: Amount { minor_unit_count: 1000 }
right: Amount { minor_unit_count: 999 }
error: test run failed
  × Task products_ledger_core_amount:cargo/crate failed to run.
  ╰─▶ Process cargo failed: exit code 100
```

### `<crate>:cargo/vocabulary`

Broken by a value named `zebra` in `products_ledger_core_amount`.

```
[LANGUAGE] crates/products/ledger/core/amount/src/lib.rs:33:13: `zebra` is not made of words of this crate's vocabulary.
[LANGUAGE] crates/products/ledger/core/amount/src/lib.rs:34:32: `zebra` is not made of words of this crate's vocabulary.
  × Task products_ledger_core_amount:cargo/vocabulary failed to run.
```

### `<crate>:cargo/coverage`

Broken by a function `negate_amount` no test calls.

```
[COVERAGE] crates/products/ledger/core/amount/src/lib.rs:18:5: no test covers this region.
[COVERAGE] crates/products/ledger/core/amount/src/lib.rs:19:13: no test covers this region.
[COVERAGE] crates/products/ledger/core/amount/src/lib.rs:19:32: no test covers this region.
[COVERAGE] crates/products/ledger/core/amount/src/lib.rs:20:9: no test covers this region.
[COVERAGE] crates/products/ledger/core/amount/src/lib.rs:21:5: no test covers this region.
  × Task products_ledger_core_amount:cargo/coverage failed to run.
```

### `the tag relationships of moon`

Broken by a development dependency of `products_ledger_core_amount`, a crate of the domain, on `products_ledger_application`.

```
  × Invalid tag relationship: Project products_ledger_core_amount with tag
  │ #domain cannot depend on project products_ledger_application. The tag
  │ #domain requires a dependency to have one of the following tags: #domain,
  │ #domain_driven_design, #tool, #domain.
```

### `the tag nostd of moon`

Broken on the seed by `gates_coverage_core_span`, tagged `nostd` for the probe, depending on
`stack_domain_driven_design_adapter_repository_memory`, a crate built with the standard library,
which every tag of a layer would admit.

```
  × Invalid tag relationship: Project gates_coverage_core_span with tag #nostd
  │ cannot depend on project
  │ stack_domain_driven_design_adapter_repository_memory. The tag #nostd
  │ requires a dependency to have one of the following tags: #nostd, #tool,
  │ #nostd.
```

### `<crate>:cargo/compilation/web_assembly`

Broken by `extern crate std;` in the `lib.rs` of `stack_domain_driven_design_core`.

```
error[E0463]: can't find crate for `std`
 --> crates/stack/domain_driven_design/core/src/lib.rs:4:1
  |
4 | extern crate std;
  | ^^^^^^^^^^^^^^^^^ can't find crate
  |
  = note: the `wasm32v1-none` target may not support the standard library

For more information about this error, try `rustc --explain E0463`.
error: could not compile `stack_domain_driven_design_core` (lib) due to 1 previous error

  × Task stack_domain_driven_design_core:cargo/compilation/web_assembly failed
  │ to run.
  ╰─▶ Process cargo failed: exit code 101
```

### `the hook commit-msg`

Broken by `git commit -m "start harbor" -m "Refs: 1"`.

```
[COMMIT] the subject is not a conventional commit: start harbor
[COMMIT] the message must not contain a trailer, but has: Refs: 1
```

## Running one by hand

A single gate is a way to look at one failure and says nothing about the tree.

```
nix develop --command moon run workspace:nix/build/statix
nix build --print-build-logs .#checks.x86_64-linux.statix
nix develop --command cargo run --release --locked --package gates_vocabulary_gate -- crates/<path>
```
