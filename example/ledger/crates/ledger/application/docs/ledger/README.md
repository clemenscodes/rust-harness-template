# The ledger

`Ledger::from(account_repository)` makes the service over a repository of the accounts. Its
`dispatch_command(posting)` hands the posting to the repository and yields the new balance, or a
`LedgerError` when the repository fails.
