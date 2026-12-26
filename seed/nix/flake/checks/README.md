# checks

The checks of the flake, one attribute for every gate that a copy of the tree can run.

`nextest` runs pure unit tests, which start no program and touch no infrastructure. A crate whose
tests reach a browser, an X server, a compositor, a GPU driver, a sound server or the input devices
has end-to-end tests: its attribute `check` names `endToEnd = true`, and its checks run them
through `cargo test` under the runner of its target, the `wasm-bindgen-test-runner` in one headless
Chromium for a crate of the browser, and `nix/flake/packages/test_processes` for a native crate, one
process for every test, each bounded. The `default-filter` of `.config/nextest.toml` leaves out every
such crate in every profile, so `cargo nextest run` on a machine never reaches them, and the gate
`test` refuses a crate that names `endToEnd = true` and is outside that filter.

Every crate of the flake gets its check `<crate>`, which builds and tests it, and its check
`coverage-<crate>`; every crate that has a context under `crates/gates/vocabulary/gate/src/domain/contexts`
gets its check `vocabulary-<crate>`. Every crate whose `nix/default.nix` names
`compilationTargets` gets its check `compilation-<target>-<crate>` for every target it names, as
`compilation/README.md` states. Beside them are the gates of the whole tree: `format`, `statix`,
`deadnix`, `comment`, `unsafe-code`, `ubiquitous-language`, `participle`, `sibling`, `verb`,
`unused-term`, `rustfmt`, `word`, `signature`, `interface`, `test`, `layer`, `adapter`,
`dependencies`, `crate-name`, `pipeline`, `outputs`, `book`, `shell` and `license`. Each check reads
only the paths it needs, cut out of the tree. `docs/GATES.md` states what each refuses and what
it prints.

The paths the checks of a crate read come from Cargo: `nix/lib/crate_paths` follows the path
dependencies of its `Cargo.toml` and takes the manifest and the sources of every crate it reaches.
The `nix/default.nix` of a crate names by hand only what Cargo does not name: `compilationPaths`,
what compiling the crate reads besides its sources, such as a `build.rs`, which every crate that
reaches it receives too, and `testPaths`, what its own tests read, such as `tests/assets`.

A crate whose tests need more than Rust names it in the attribute `check` of its
`nix/default.nix`: a function of the packages it names, called with `callPackage`, that yields
the `inputs` its tests link and load and the `environment` they run in, such as
`{ postgresql }: { endToEnd = true; inputs = [ postgresql ]; environment = { DATABASE_PROGRAM = "${postgresql}/bin/postgres"; }; }`,
which starts a real PostgreSQL for the tests of an adapter. The checks `<crate>`
and `coverage-<crate>` of that crate receive both. A crate that names nothing gets nothing, and
its checks are the derivations they were before.

A crate whose tests need more for coverage alone names the attribute `coverageCheck`, a function of
the packages it names, called with `callPackage`, whose result extends what the attribute `check`
names for the check `coverage-<crate>` alone: the `arguments` of `cargo llvm-cov`, the `tools` the
build runs and the `environment`, added to the one of `check`.

The generators of the checks `browser-<crate>` and `feature-<feature>-<crate>` are left out of this
repository. A product that ships for the browser or declares Cargo features in a program lifts them
from the repository this harness comes from.

The gates that judge the production code of Rust read what `tool_vocabulary --tokens` prints, so they
read what Rust tokenizes and what syn declares and never a string, a comment or a test module.
`dependency_table` is no check: it is the program that prints the dependencies between the crates
for `dependencies`, `layer` and `adapter`.
