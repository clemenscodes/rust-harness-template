# ledger_core_account

The account of a ledger. `Account` in `lib.rs` is an `Entity` and an `AggregateRoot` of
`domain_driven_design_application`, named by its `name::AccountName`, and has its balance as an
`Amount` of `ledger_core_amount`. A posting adds an amount to the balance and returns the
account it makes, so no account ever changes.

It builds without the standard library, and only `ledger_application` names it.

It belongs to the layer of the domain and has the tags `ledger` and `domain`. It declares no
port: the repository that stores the accounts is a port of `ledger_application`. Its tests
are pure unit tests, run by `cargo nextest run --profile debug -p ledger_core_account`.

## The book

- [The account](docs/account/README.md)
- [The name](docs/name/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
