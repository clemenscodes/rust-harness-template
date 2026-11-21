# The arguments

`LedgerArguments` reads `--account` and `--amount` with clap. Its `try_respond_exit_code` starts the
runtime, composes the ledger over the repository of the accounts in memory, dispatches the posting,
writes the balance to the report or the error to the errors, and yields the exit code of the
program.
