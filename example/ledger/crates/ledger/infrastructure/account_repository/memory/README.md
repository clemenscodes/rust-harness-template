# ledger_infrastructure_account_repository_memory

The repository of the accounts of the ledger in memory. `AccountRepository` in `lib.rs` fills the
driven port `repository::AccountRepository` of `ledger_application`. It knows the port and the
types that cross it, and never the core of the ledger.

`AccountRepository::try_from(())` starts the actor that owns the records on the current runtime of
tokio, and is an error outside a runtime.

It belongs to the infrastructure and has the tags `ledger` and `infrastructure`. Its tests run
on a runtime of tokio of one thread, run by
`cargo nextest run --profile debug -p ledger_infrastructure_account_repository_memory`.

## The book

- [The repository of the accounts](docs/account_repository/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
