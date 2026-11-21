# products_ledger_presentation_command_line

The command line of the ledger, the program `products_ledger_presentation_command_line`.

```
products_ledger_presentation_command_line --account cash --amount 1250
```

It posts the amount, in minor units, to the account of that name and prints the new balance of the
account on the standard output. An error goes to the standard error and ends the program with a
failure.

It is the presentation of the ledger: it reaches the application, `products_ledger_application`,
and composes the one adapter it needs, the repository of the accounts in memory of
`products_ledger_adapter_account_repository_memory`, never a crate of the core. It starts a runtime
of tokio with many threads, so the actor of that repository runs beside the use case. Since the
repository lives in memory, every run starts from empty accounts.

It belongs to the presentation and carries the tags `ledger` and `presentation`. Its tests run the
program through its arguments, run by
`cargo nextest run --profile debug -p products_ledger_presentation_command_line`.

## The book

- [The arguments](docs/arguments/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
