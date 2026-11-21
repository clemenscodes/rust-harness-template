# The ledger example

A worked first product: five crates that cross all four layers, written in the style of
`seed/docs/STYLE.md` with full coverage. The program posts an amount to an account and prints the
balance:

```
nix develop --command cargo run --release --package products_ledger_presentation_command_line -- --account cash --amount 1250
```

| Crate | Layer | What it shows |
|---|---|---|
| `crates/products/ledger/core/amount` | domain | a value object over a primitive, `From`, `Add`, `Display` |
| `crates/products/ledger/core/account` | domain | an entity and aggregate root with its identity, and a command |
| `crates/products/ledger/application` | application | a use case, its driven port `repository::AccountRepository`, its own types in front of the core |
| `crates/products/ledger/adapter/account_repository/memory` | infrastructure | an adapter that fills the port over the generic repository in memory of the stack |
| `crates/products/ledger/presentation/command_line` | presentation | a program: clap, the composition of the adapter, a `main` that only wires, and the `map_err` and `and_then` chain that keeps it fully covered |

| File | What it is |
|---|---|
| `contexts/products/ledger/**/mod.rs` | the contexts of the five crates, copied to `crates/gates/vocabulary/gate/src/domain/contexts/products/ledger` |
| `contexts/compose_ledger_context_outcomes.rs.txt` | the function `contexts/mod.rs` gains for the product |
| `contexts/ledger_terms.json` | the terms in the form `tools/write_context_modules.py` reads |

Adding it to a fresh seed is exactly Phase 2 of `BOOTSTRAP.md`: the crates, the members and
workspace dependencies, the list of crates of the flake, the tag `ledger`, the contexts, their
composition, the terms `Products`, `Ledger`, `Account`, `Amount` and
`Compose Ledger Context Outcomes` in the context of the gate, the books, fifteen rows of
`docs/OUTPUTS.md`, and one decision of the owner: the noun `Posting`, which ends in -ing, joins the
nouns of `nix/flake/checks/participle`. That was done on 2026-11-17 on a copy of the seed, and the
gate of that time and `nix flake check` passed; the gate is now
`moon ci --downstream deep --include-relations`, as `seed/docs/GATES.md` states.
