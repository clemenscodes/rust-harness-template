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

Each crate defines its terms in its `vocabulary.toml`, and `gates book` prints its book from it.

Adding it to a fresh seed is exactly Phase 2 of `BOOTSTRAP.md`: the crates, the members and
workspace dependencies, the tag `ledger`, and one decision of the owner: the noun `Posting`, which
ends in -ing, joins `nouns` in `gates/setting.toml`, as `setting.toml` beside this file states it.
