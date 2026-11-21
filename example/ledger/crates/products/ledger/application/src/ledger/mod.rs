use crate::balance::Balance;
use crate::error::Error;
use crate::posting::Posting;
use crate::repository::AccountRepository;
use products_ledger_core_account::Account;
use products_ledger_core_account::name::AccountName;
use stack_domain_driven_design_core::application_service::ApplicationService;
use stack_domain_driven_design_core::command::CommandHandler;
use stack_domain_driven_design_core::dispatch::Dispatch;
use stack_domain_driven_design_core::layer::{ApplicationLayer, Layer};
use stack_domain_driven_design_core::repository::{
    Addition, AggregatePresence, OutcomePresence, Repository,
};

type LedgerError<AccountRepositoryType> = Error<
    <AccountRepositoryType as Repository<Account>>::Error,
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

impl<AccountRepositoryType> Ledger<AccountRepositoryType>
where
    AccountRepositoryType: AccountRepository + Sync,
{
    async fn try_open_account(
        &self,
        account_name: &AccountName,
    ) -> Result<(), LedgerError<AccountRepositoryType>> {
        let Self { account_repository } = self;
        let account_presence = account_repository
            .try_read_aggregate(account_name)
            .await
            .map_err(|error| Error::Repository { error })?;
        match account_presence {
            AggregatePresence::Presence { .. } => Ok(()),
            AggregatePresence::Absence => {
                let opened_account = Account::from(account_name.clone());
                let addition = account_repository
                    .try_add_aggregate(&opened_account)
                    .await
                    .map_err(|error| Error::Repository { error })?;
                match addition {
                    Addition::Insertion | Addition::Collision => Ok(()),
                }
            }
        }
    }

    async fn try_post_amount(
        &self,
        posting: Posting,
    ) -> Result<Balance, LedgerError<AccountRepositoryType>> {
        let account_name = posting.account_name().clone();
        self.try_open_account(&account_name).await?;
        let Self { account_repository } = self;
        let dispatch = Dispatch::from((account_name.clone(), posting));
        let outcome_presence = account_repository
            .try_change_aggregate(dispatch)
            .await
            .map_err(|error| Error::Repository { error })?;
        match outcome_presence {
            OutcomePresence::Presence { outcome } => Ok(Balance::from(outcome)),
            OutcomePresence::Absence => Err(Error::Absence { account_name }),
        }
    }
}

impl<AccountRepositoryType> CommandHandler<Posting> for Ledger<AccountRepositoryType>
where
    AccountRepositoryType: AccountRepository + Sync,
    <AccountRepositoryType as Repository<Account>>::Error: Send,
{
    type Outcome = Result<Balance, LedgerError<AccountRepositoryType>>;

    fn dispatch_command(&self, posting: Posting) -> impl Future<Output = Self::Outcome> + Send {
        self.try_post_amount(posting)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::runtime::Builder;

    mod helper {
        use products_ledger_core_account::Account;
        use products_ledger_core_account::name::AccountName;
        use stack_domain_driven_design_core::adapter::Adapter;
        use stack_domain_driven_design_core::command::Command;
        use stack_domain_driven_design_core::dispatch::Dispatch;
        use stack_domain_driven_design_core::entity::Entity;
        use stack_domain_driven_design_core::layer::{InfrastructureLayer, Layer};
        use stack_domain_driven_design_core::port::{DrivenPort, Port};
        use stack_domain_driven_design_core::repository::{
            Addition, AggregatePresence, Aggregates, Identities, OutcomePresence, Repository,
        };
        use std::collections::BTreeMap;
        use std::sync::Mutex;

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub(super) enum Error {
            ReadAggregate,
            AddAggregate,
            ChangeAggregate,
            Absence,
        }

        #[derive(Debug)]
        pub(super) struct AccountRepository {
            aggregates: Mutex<BTreeMap<AccountName, Account>>,
            error: Option<Error>,
        }

        impl From<Option<Error>> for AccountRepository {
            fn from(error: Option<Error>) -> Self {
                let aggregates = Mutex::new(BTreeMap::new());
                Self { aggregates, error }
            }
        }

        impl Layer for AccountRepository {
            type Layer = InfrastructureLayer;
        }

        impl Adapter for AccountRepository {}

        impl Port for AccountRepository {}

        impl DrivenPort for AccountRepository {}

        impl crate::repository::AccountRepository for AccountRepository {}

        impl Repository<Account> for AccountRepository {
            type Error = String;

            async fn try_read_aggregate(
                &self,
                identity: &AccountName,
            ) -> Result<AggregatePresence<Account>, Self::Error> {
                if self.error == Some(Error::ReadAggregate) {
                    return Err(String::from("the store is broken"));
                }
                let aggregates = self.aggregates.lock().unwrap();
                let stored_aggregate = aggregates.get(identity).cloned();
                Ok(AggregatePresence::from(stored_aggregate))
            }

            async fn try_read_aggregates(
                &self,
                _: &Identities<AccountName>,
            ) -> Result<Aggregates<Account>, Self::Error> {
                Ok(Aggregates::from_iter([]))
            }

            async fn try_add_aggregate(&self, account: &Account) -> Result<Addition, Self::Error> {
                if self.error == Some(Error::AddAggregate) {
                    return Err(String::from("the store is broken"));
                }
                let mut aggregates = self.aggregates.lock().unwrap();
                aggregates.insert(account.identity().clone(), account.clone());
                Ok(Addition::Insertion)
            }

            async fn try_save_aggregate(&self, _: &Account) -> Result<(), Self::Error> {
                Ok(())
            }

            async fn try_change_aggregate<CommandType>(
                &self,
                dispatch: Dispatch<AccountName, CommandType>,
            ) -> Result<OutcomePresence<CommandType::Outcome>, Self::Error>
            where
                CommandType: Command<Account> + Send + 'static,
                CommandType::Outcome: Send + 'static,
            {
                match self.error {
                    Some(Error::ChangeAggregate) => Err(String::from("the store is broken")),
                    Some(Error::Absence) => Ok(OutcomePresence::Absence),
                    Some(Error::ReadAggregate | Error::AddAggregate) | None => {
                        let mut aggregates = self.aggregates.lock().unwrap();
                        let identity = dispatch.identity();
                        let account = aggregates.get(&identity).cloned().unwrap();
                        let change = dispatch.command().change_aggregate(account);
                        aggregates.insert(identity, change.aggregate().clone());
                        let outcome = change.outcome();
                        Ok(OutcomePresence::Presence { outcome })
                    }
                }
            }

            async fn try_delete_aggregate(
                &self,
                _: &AccountName,
            ) -> Result<AggregatePresence<Account>, Self::Error> {
                Ok(AggregatePresence::Absence)
            }
        }
    }

    #[test]
    fn postings_to_an_account_open_it_and_add_up_to_its_balance() {
        let runtime = Builder::new_current_thread().build().unwrap();
        let account_repository = helper::AccountRepository::from(None);
        let ledger = Ledger::from(account_repository);
        let posting = Posting::from((String::from("cash"), 1250));

        let balance = runtime.block_on(ledger.dispatch_command(posting.clone()));
        let outcome = runtime.block_on(ledger.dispatch_command(posting));

        assert_eq!(balance.unwrap().minor_unit_count(), 1250);
        assert_eq!(outcome.unwrap().minor_unit_count(), 2500);
    }

    #[test]
    fn an_account_that_is_gone_when_the_posting_arrives_is_an_error() {
        let runtime = Builder::new_current_thread().build().unwrap();
        let account_repository = helper::AccountRepository::from(Some(helper::Error::Absence));
        let ledger = Ledger::from(account_repository);
        let posting = Posting::from((String::from("cash"), 1250));

        let outcome = runtime.block_on(ledger.dispatch_command(posting));

        let account_name = AccountName::from(String::from("cash"));
        assert_eq!(outcome, Err(Error::Absence { account_name }));
    }

    #[test]
    fn a_repository_that_fails_to_read_is_an_error() {
        let runtime = Builder::new_current_thread().build().unwrap();
        let account_repository = helper::AccountRepository::from(Some(
            helper::Error::ReadAggregate,
        ));
        let ledger = Ledger::from(account_repository);
        let posting = Posting::from((String::from("cash"), 1250));

        let outcome = runtime.block_on(ledger.dispatch_command(posting));

        let error = String::from("the store is broken");
        assert_eq!(outcome, Err(Error::Repository { error }));
    }

    #[test]
    fn a_repository_that_fails_to_add_is_an_error() {
        let runtime = Builder::new_current_thread().build().unwrap();
        let account_repository = helper::AccountRepository::from(Some(helper::Error::AddAggregate));
        let ledger = Ledger::from(account_repository);
        let posting = Posting::from((String::from("cash"), 1250));

        let outcome = runtime.block_on(ledger.dispatch_command(posting));

        let error = String::from("the store is broken");
        assert_eq!(outcome, Err(Error::Repository { error }));
    }

    #[test]
    fn a_repository_that_fails_to_change_is_an_error() {
        let runtime = Builder::new_current_thread().build().unwrap();
        let account_repository = helper::AccountRepository::from(Some(
            helper::Error::ChangeAggregate,
        ));
        let ledger = Ledger::from(account_repository);
        let posting = Posting::from((String::from("cash"), 1250));

        let outcome = runtime.block_on(ledger.dispatch_command(posting));

        let error = String::from("the store is broken");
        assert_eq!(outcome, Err(Error::Repository { error }));
    }
}
