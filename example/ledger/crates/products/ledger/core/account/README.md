# products_ledger_core_account

The account of a ledger. `Account` in `lib.rs` is an `Entity` and an `AggregateRoot` of
`stack_domain_driven_design_core`, named by its `name::AccountName`, and keeps its balance as an
`Amount` of `products_ledger_core_amount`. A posting adds an amount to the balance and returns the
account it makes, so the account never changes in place.

It belongs to the layer of the domain and carries the tags `ledger` and `domain`. It declares no
port: the repository that keeps the accounts is a port of `products_ledger_application`. Its tests
are pure unit tests, run by `cargo nextest run --profile debug -p products_ledger_core_account`.

## The book

- [The account](docs/account/README.md)
- [The name](docs/name/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
