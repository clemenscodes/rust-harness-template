# products_ledger_application

The use cases of the ledger. `ledger::Ledger` is the application service: it handles the command
`posting::Posting`, which posts an amount to an account by its name, opens the account where it
does not exist yet, and gives back the new `balance::Balance` of the account in the language of
the application, so no presentation names a crate of the core.

It belongs to the layer of the application and carries the tags `ledger` and `application`. It
declares the driven port `repository::AccountRepository`, the repository of the accounts, which an
adapter under `crates/products/ledger/adapter/account_repository` fills. Its tests fill that port
with a fixed repository of their own and run on a runtime of tokio of one thread, run by
`cargo nextest run --profile debug -p products_ledger_application`.

## The book

- [The ledger](docs/ledger/README.md)
- [The posting](docs/posting/README.md)
- [The balance](docs/balance/README.md)
- [The repository](docs/repository/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
