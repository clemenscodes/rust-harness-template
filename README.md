# Rust harness template

A domain-free starting point for a Rust repository with the engineering discipline of Dusk
Requiem: domain driven design, hexagonal architecture enforced by the crate graph, a strict naming
style checked by gates, Nix for reproducible checks, moon for a cached CI, and hooks that keep
agents inside the rules.

Distilled from `~/.local/src/duskrequiem` at commit `1f2174f63` (2026-11-17), then driven end to
end by a fresh agent, and the defects it found folded back in.

## What is here

| Path | What it is |
|---|---|
| `seed/` | a complete repository named Harbor with no product: every gate, the dev shell, the building blocks of domain driven design, the repository in memory, the tools of the vocabulary and the coverage. `moon ci --downstream deep --include-relations` and `nix flake check` pass on it as it is |
| `BOOTSTRAP.md` | the playbook: rename the seed, add the first product crate by crate, prove every gate |
| `PRINCIPLES.md` | the whole discipline on one page, for a person who wants the idea before the rules |
| `example/ledger/` | a worked first product across all four layers, with its contexts |
| `crate_scaffold/` | the files of one new crate, with placeholders |
| `tools/` | `write_context_modules.py` writes context modules of the vocabulary from a JSON file of terms; `prune_unused_terms.py` deletes the terms the gate reports as unused |

The binding documents are `seed/CLAUDE.md` and the files directly in `seed/docs`: `STYLE.md`,
`ARCHITECTURE.md`, `GATES.md`, `TOOLCHAIN.md`, `OUTPUTS.md`, `ROADMAP.md`.

## Verified

On copies in a scratch directory. The runs up to 2026-11-18 used the gate of that time, the command
without flags over crate tasks with `runInCI: 'always'`, which the gate
`moon ci --downstream deep --include-relations` replaced on 2026-11-21:

| Run | Result |
|---|---|
| `seed/` as it is, 2026-11-17 | the gate of that time exit 0 (185 tasks), `nix flake check` exit 0 |
| Phase 1 of `BOOTSTRAP.md`, renamed to Anchor, cold | the gate of that time exit 0 in 71 s on a warm Nix store |
| Phase 2 with `example/ledger` | the gate of that time exit 0 (210 tasks), `nix flake check` exit 0, the program prints the balance |
| `seed/` after the harness fixes taken back from Dusk Requiem | the gate of that time exit 0, `nix flake check` exit 0 |
| `seed/` with `NATIVE_TEST_RUNNER` in the dev shell, on 2026-11-18, which the end-to-end crate `gates_coverage_adapter_process` reads and the shell had left out | the gate of that time exit 0 (247 tasks) on a fresh copy, without the variable in the outer environment |
| `seed/` with the gate `word` reading every file, tests, strings, comments and documents included, the forms of `seed/nix/flake/checks/word/refused_forms.txt` refused in every text and every name, and the commit gate reading every message, on 2026-11-23 | `moon ci --downstream deep --include-relations` exit 0 (281 tasks) |

The harness fixes of 2026-11-17, found in Dusk Requiem: every crate task lists its own sources as
inputs; the coverage judge counts only regions under the crate's own `src`; a crate check without
`inputs` gets empty defaults; and `nix run .#vocabulary` and `.#coverage` name their programs.

The harness fixes of 2026-11-21, found in xbreak: moon judges a task affected by its own inputs, and
along its `deps` only with `--downstream deep`, which follows dependents of any depth, and
`--include-relations`, which counts a task an affected dependency marks, so the gate is
`moon ci --downstream deep --include-relations`, every page names it with both flags, and the hook
`.claude/hooks/moon-ci-relation-rule.sh` stops a run without them. `runInCI: 'always'` is gone,
since it switched the affected check off instead of feeding it the relations. Every project declares
its own inputs: a crate inherits the tasks `sources` and `documents`, the root `moon.yml` lists only
paths of the root and depends on `#crate:sources` and `#crate:documents`, and the gate `pipeline`
counts such a dependency as an input. The tests that create a directory in the temporary directory
name it with the identifier of their process, since the gate runs the tests and the coverage of one
crate side by side in two processes.

## How to use it

Start a fresh agent in an empty directory and hand it this prompt:

```
Start a new repository from the template at ~/.local/src/rust-harness-template.
Read README.md, PRINCIPLES.md and BOOTSTRAP.md there, then seed/CLAUDE.md and every file
directly in seed/docs, before you change anything. Follow BOOTSTRAP.md.
Project: <Name>, snake case <name>. First product: <product>.
The real path: <where a fix has to be seen working>.
Stop after each phase, report what moon ci --downstream deep --include-relations says, and wait for me.
```
