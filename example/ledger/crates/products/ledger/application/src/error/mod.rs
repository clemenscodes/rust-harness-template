use products_ledger_core_account::name::AccountName;
use stack_domain_driven_design_core::layer::{ApplicationLayer, Layer};
use stack_domain_driven_design_core::repository;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LedgerError<RepositoryError> {
    Repository { error: RepositoryError },
    Absence { account_name: AccountName },
}

impl<RepositoryError> From<repository::RepositoryError<AccountName, RepositoryError>>
    for LedgerError<RepositoryError>
{
    fn from(error: repository::RepositoryError<AccountName, RepositoryError>) -> Self {
        match error {
            repository::RepositoryError::Absence { identity } => Self::Absence {
                account_name: identity,
            },
            repository::RepositoryError::Repository { error } => Self::Repository { error },
        }
    }
}

impl<RepositoryError> Layer for LedgerError<RepositoryError> {
    type Layer = ApplicationLayer;
}

impl<RepositoryError: fmt::Display> fmt::Display for LedgerError<RepositoryError> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Repository { error } => {
                write!(formatter, "the repository of the accounts failed: {error}")
            }
            Self::Absence { account_name } => {
                write!(
                    formatter,
                    "the account {account_name} is gone from its repository"
                )
            }
        }
    }
}

impl<RepositoryError: fmt::Debug + fmt::Display> core::error::Error
    for LedgerError<RepositoryError>
{
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_repository_error_reads_as_that_error() {
        let error: LedgerError<String> = LedgerError::Repository {
            error: String::from("the channel is closed"),
        };

        let text = error.to_string();

        let expectation = "the repository of the accounts failed: the channel is closed";
        assert_eq!(text, expectation);
    }

    #[test]
    fn an_absent_account_is_an_error_that_names_the_account() {
        let account_name = AccountName::from(String::from("cash"));
        let error: LedgerError<String> = LedgerError::Absence { account_name };

        let text = error.to_string();

        assert_eq!(text, "the account cash is gone from its repository");
    }
}
