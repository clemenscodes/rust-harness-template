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
| `seed/` | a complete repository named Harbor with no product: the dev shell, the checks, the tasks of moon, the hooks and the binding documents. `moon ci --downstream deep --include-relations` and `nix flake check` pass on it as it is |
| `BOOTSTRAP.md` | the playbook: rename the seed, add the first product crate by crate, prove every gate |
| `PRINCIPLES.md` | the whole discipline on one page, for a person who wants the idea before the rules |
| `example/ledger/` | a worked first product across all four layers |
| `crate_scaffold/` | the files of one new crate, with placeholders |

The binding documents are `seed/CLAUDE.md` and the files directly in `seed/docs`: `STYLE.md`,
`ARCHITECTURE.md`, `GATES.md`, `TOOLCHAIN.md`, `OUTPUTS.md`, `ROADMAP.md`.

## What a project links

A project contains no copy of what every project shares. Its root `Cargo.toml` links it, `Cargo.lock`
pins the commit, and `cargo update --package <crate>` takes the newest one:

| Repository | What it is |
|---|---|
| `rust-harness-gates` | the gates: rules and words as data, and one program that reads them. `gates/src/main.rs` calls it |
| `ddd` | the building blocks of domain driven design as traits, and the generic repository in memory |

The first build of a project fetches `rust-harness-gates` over ssh, since that repository is private,
so a runner of the CI needs a key that reads it.

## Verified

On 2026-12-26, on copies in a scratch directory:

| Run | Result |
|---|---|
| `seed/` as it is | `moon ci --downstream deep --include-relations` exit 0, `nix flake check` exit 0 |
| Phase 2 of `BOOTSTRAP.md` with `example/ledger` | both exit 0, 22 tests, the program prints the balance |
| the same with a name outside the vocabulary, a region without a test, and a crate of the domain that depends on the adapter from `ddd` | `language`, `coverage`, `layer` and `adapter` refuse it |
| the gates against the ones they replace | the same findings, line by line, on code that breaks the rules |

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
