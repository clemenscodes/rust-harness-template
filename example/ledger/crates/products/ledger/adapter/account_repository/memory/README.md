# products_ledger_adapter_account_repository_memory

The repository of the accounts of the ledger in memory. `AccountRepository` in `lib.rs` fills the
driven port `repository::AccountRepository` of `products_ledger_application`. It keeps the accounts
in the one repository in memory of every family, `stack_domain_driven_design_adapter_repository_memory`,
an actor on the current runtime of tokio, so the ledger keeps no copy of it, and it hands each
request on to that repository by the name of the account.

`AccountRepository::try_from(())` starts the actor and is an error outside a runtime of tokio.

It belongs to the infrastructure and carries the tags `ledger` and `infrastructure`. Its tests run
on a runtime of tokio of one thread, run by
`cargo nextest run --profile debug -p products_ledger_adapter_account_repository_memory`.

## The book

- [The repository of the accounts](docs/account_repository/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
