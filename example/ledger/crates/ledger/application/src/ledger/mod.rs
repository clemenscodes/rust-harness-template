use crate::balance::Balance;
use crate::error::LedgerError;
use crate::posting::Posting;
use crate::repository::AccountRepository;
use domain_driven_design_application::application_service::ApplicationService;
use domain_driven_design_application::command::CommandHandler;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};

type LedgerRepositoryError<AccountRepositoryType> = LedgerError<
    <AccountRepositoryType as AccountRepository>::RepositoryError,
>;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Ledger<AccountRepositoryType> {
    account_repository: AccountRepositoryType,
}

impl<AccountRepositoryType> Layer for Ledger<AccountRepositoryType> {
    type Layer = ApplicationLayer;
}

impl<AccountRepositoryType> ApplicationService for Ledger<AccountRepositoryType> {}

impl<AccountRepositoryType> From<AccountRepositoryType> for Ledger<AccountRepositoryType> {
    fn from(account_repository: AccountRepositoryType) -> Self {
        Self { account_repository }
    }
}

impl<AccountRepositoryType> CommandHandler<Posting> for Ledger<AccountRepositoryType>
where
    AccountRepositoryType: AccountRepository + Sync,
    AccountRepositoryType::RepositoryError: Send,
{
    type Outcome = Result<Balance, LedgerRepositoryError<AccountRepositoryType>>;

    async fn dispatch_command(&self, posting: Posting) -> Self::Outcome {
        let Self { account_repository } = self;
        let account_record = account_repository.try_change_record(posting).await?;
        Ok(Balance::from(&account_record))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record::AccountRecord;
    use tokio::runtime::Builder;

    mod helper {
        use crate::posting::Posting;
        use crate::record::AccountRecord;
        use domain_driven_design_application::adapter::Adapter;
        use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
        use domain_driven_design_application::port::{DrivenPort, Port};

        #[derive(Clone, Debug)]
        pub(super) struct AccountRepository {
            outcome: Result<AccountRecord, String>,
        }

        impl From<Result<AccountRecord, String>> for AccountRepository {
            fn from(outcome: Result<AccountRecord, String>) -> Self {
                Self { outcome }
            }
        }

        impl Layer for AccountRepository {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for AccountRepository {}

        impl Port for AccountRepository {}

        impl DrivenPort for AccountRepository {}

        impl crate::repository::AccountRepository for AccountRepository {
            type RepositoryError = String;

            async fn try_change_record(
                &self,
                posting: Posting,
            ) -> Result<AccountRecord, Self::RepositoryError> {
                let Self { outcome } = self;
                let stored_record = outcome.clone()?;
                Ok(posting.change_record(Some(stored_record)))
            }
        }
    }

    #[test]
    fn a_posting_yields_the_new_balance_of_the_account() {
        let runtime = Builder::new_current_thread().build().unwrap();
        let account_record = AccountRecord::from((String::from("cash"), 1250));
        let account_repository = helper::AccountRepository::from(Ok(account_record));
        let ledger = Ledger::from(account_repository);
        let posting = Posting::from((String::from("cash"), 1250));

        let balance = runtime.block_on(ledger.dispatch_command(posting));

        assert_eq!(balance.unwrap().minor_unit_count(), 2500);
    }

    #[test]
    fn a_repository_that_fails_is_an_error() {
        let runtime = Builder::new_current_thread().build().unwrap();
        let error = String::from("the store is broken");
        let account_repository = helper::AccountRepository::from(Err(error.clone()));
        let ledger = Ledger::from(account_repository);
        let posting = Posting::from((String::from("cash"), 1250));

        let outcome = runtime.block_on(ledger.dispatch_command(posting));

        assert_eq!(outcome, Err(LedgerError::from(error)));
    }
}
