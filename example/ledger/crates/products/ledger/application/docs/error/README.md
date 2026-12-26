# The error

`LedgerError::Repository` contains the error of the repository of the accounts, and
`LedgerError::Absence` names an account that is gone from its repository when a posting reaches it.
The error of the repository, `repository::RepositoryError` of `stack_domain_driven_design_core`,
converts into it through `From`: its `Absence` becomes `LedgerError::Absence` with the name of the
account, and its `Repository` becomes `LedgerError::Repository`.
