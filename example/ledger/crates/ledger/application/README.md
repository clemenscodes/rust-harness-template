# ledger_application

The use cases of the ledger. `ledger::Ledger` is the application service: it handles the command
`posting::Posting`, which posts an amount to an account by its name, opens the account where it
does not exist yet, and gives back the new `balance::Balance` of the account.

It is the only crate that names the core of the ledger. Everyone else, the adapters and the
presentation of the ledger included, sees the types of the application alone, such as the
`record::AccountRecord` an adapter stores.

It belongs to the layer of the application and has the tags `ledger` and `application`. It
declares the driven port `repository::AccountRepository`, which an adapter under
`crates/ledger/infrastructure/account_repository` fills. Its tests fill that port with a fixed
repository of their own and run on a runtime of tokio of one thread, run by
`cargo nextest run --profile debug -p ledger_application`.

## The book

- [The ledger](docs/ledger/README.md)
- [The posting](docs/posting/README.md)
- [The record](docs/record/README.md)
- [The balance](docs/balance/README.md)
- [The repository](docs/repository/README.md)
- [The error](docs/error/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
