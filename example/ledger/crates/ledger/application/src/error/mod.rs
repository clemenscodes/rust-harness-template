use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LedgerError<RepositoryError> {
    error: RepositoryError,
}

impl<RepositoryError> From<RepositoryError> for LedgerError<RepositoryError> {
    fn from(error: RepositoryError) -> Self {
        Self { error }
    }
}

impl<RepositoryError> Layer for LedgerError<RepositoryError> {
    type Layer = ApplicationLayer;
}

impl<RepositoryError: fmt::Display> fmt::Display for LedgerError<RepositoryError> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Self { error } = self;
        write!(formatter, "the repository of the accounts failed: {error}")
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
    fn a_ledger_error_reads_as_the_error_of_its_repository() {
        let error = LedgerError::from("the channel is closed");

        let text = error.to_string();

        let expectation = "the repository of the accounts failed: the channel is closed";
        assert_eq!(text, expectation);
    }
}
