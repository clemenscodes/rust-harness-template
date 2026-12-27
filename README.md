# Rust harness template

A domain-free starting point for a Rust repository with the engineering discipline of Dusk
Requiem: domain driven design, hexagonal architecture enforced by the crate graph, a strict naming
style checked by gates, Nix for reproducible checks, moon for a cached gate, and hooks that bind
agents to the rules.

## What is here

| Path | What it is |
|---|---|
| `seed/` | a complete repository named Harbor with no product: the dev shell, the checks, the tasks of moon, the hooks and the binding documents. `moon ci --downstream deep --include-relations` and `nix flake check` pass on it as it is |
| `BOOTSTRAP.md` | the playbook: rename the seed, add the first product crate by crate, prove every gate |
| `PRINCIPLES.md` | the whole discipline on one page, for a person who wants the idea before the rules |
| `example/ledger/` | a worked first product across every layer |
| `crate_scaffold/` | the files of one new crate, with placeholders |

The binding documents are `seed/CLAUDE.md` and the files directly in `seed/docs`: `STYLE.md`,
`ARCHITECTURE.md`, `GATES.md`, `TOOLCHAIN.md`, `OUTPUTS.md`, `ROADMAP.md`.

## What a project links

A project contains no copy of what every project shares. It links each repository and pins the commit:

| Repository | What it is | Linked by | Newest commit |
|---|---|---|---|
| `rust-harness-gates` | the gates: rules and words as data, and one program that reads them, which the dev shell provides | an input of `flake.nix` | `nix flake update rust-harness-gates` |
| `ddd` | the building blocks of domain driven design as traits, and the generic repository in memory | the root `Cargo.toml` | `cargo update --package domain_driven_design_core` |

Both repositories are public, so the first build of a project fetches them over https without a key.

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
