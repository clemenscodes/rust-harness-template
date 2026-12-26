# The ledger

`Ledger::from(account_repository)` makes the service over a repository of the accounts. Its
`dispatch_command(posting)` reads the account the posting names, adds a new account with a
balance of zero where there is none, and then changes the account through the repository in one
step, so two postings to one account never lose each other. It yields the new balance, or an
`LedgerError` when the repository fails or the account is gone before the posting reaches it.
