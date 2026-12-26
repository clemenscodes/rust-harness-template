use products_ledger_core_account::Account;
use products_ledger_core_account::name::AccountName;
use stack_domain_driven_design_adapter_repository_memory::MemoryRepositoryError;
use stack_domain_driven_design_adapter_repository_memory::Repository;
use stack_domain_driven_design_core::adapter::Adapter;
use stack_domain_driven_design_core::command::Command;
use stack_domain_driven_design_core::dispatch::Dispatch;
use stack_domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use stack_domain_driven_design_core::port::{DrivenPort, Port};
use stack_domain_driven_design_core::repository;
use stack_domain_driven_design_core::repository::{Addition, Aggregates, Identities};
use tokio::runtime::TryCurrentError;

type AccountRepositoryError = repository::RepositoryError<AccountName, MemoryRepositoryError>;

#[derive(Clone, Debug)]
pub struct AccountRepository {
    repository: Repository<AccountName, Account>,
}

impl Layer for AccountRepository {
    type Layer = InfrastructureLayer;
}

impl Adapter for AccountRepository {}

impl Port for AccountRepository {}

impl DrivenPort for AccountRepository {}

impl TryFrom<()> for AccountRepository {
    type Error = TryCurrentError;

    fn try_from(_: ()) -> Result<Self, Self::Error> {
        let repository = Repository::try_from(())?;
        let account_repository = Self { repository };
        Ok(account_repository)
    }
}

impl repository::Repository<Account> for AccountRepository {
    type RepositoryError = MemoryRepositoryError;

    async fn try_read_aggregate(
        &self,
        account_name: &AccountName,
    ) -> Result<Account, AccountRepositoryError> {
        let Self { repository } = self;
        repository::Repository::try_read_aggregate(repository, account_name).await
    }

    async fn try_read_aggregates(
        &self,
        account_names: &Identities<AccountName>,
    ) -> Result<Aggregates<Account>, Self::RepositoryError> {
        let Self { repository } = self;
        repository::Repository::try_read_aggregates(repository, account_names).await
    }

    async fn try_add_aggregate(
        &self,
        account: &Account,
    ) -> Result<Addition, Self::RepositoryError> {
        let Self { repository } = self;
        repository::Repository::try_add_aggregate(repository, account).await
    }

    async fn try_save_aggregate(&self, account: &Account) -> Result<(), Self::RepositoryError> {
        let Self { repository } = self;
        repository::Repository::try_save_aggregate(repository, account).await
    }

    async fn try_change_aggregate<CommandType>(
        &self,
        dispatch: Dispatch<AccountName, CommandType>,
    ) -> Result<CommandType::Outcome, AccountRepositoryError>
    where
        CommandType: Command<Account> + Send + 'static,
        CommandType::Outcome: Send + 'static,
    {
        let Self { repository } = self;
        repository::Repository::try_change_aggregate(repository, dispatch).await
    }

    async fn try_delete_aggregate(
        &self,
        account_name: &AccountName,
    ) -> Result<Account, AccountRepositoryError> {
        let Self { repository } = self;
        repository::Repository::try_delete_aggregate(repository, account_name).await
    }
}

impl products_ledger_application::repository::AccountRepository for AccountRepository {}

#[cfg(test)]
mod tests {
    use super::*;
    use products_ledger_core_amount::Amount;
    use stack_domain_driven_design_core::change::Change;
    use stack_domain_driven_design_core::entity::Entity;
    use stack_domain_driven_design_core::layer::ApplicationLayer;
    use stack_domain_driven_design_core::repository::Repository as RepositoryPort;
    use tokio::runtime::Builder;

    mod fixture {
        use super::*;

        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        pub(super) struct Posting {
            pub(super) amount: Amount,
        }

        impl Layer for Posting {
            type Layer = ApplicationLayer;
        }

        impl Command<Account> for Posting {
            type Outcome = Amount;

            fn change_aggregate(self, account: Account) -> Change<Account, Self::Outcome> {
                let posted_account = account.post_amount(self.amount);
                let balance = posted_account.balance();
                Change::from((posted_account, balance))
            }
        }

        pub(super) fn account_factory() -> Account {
            let account_name = AccountName::from(String::from("cash"));
            Account::from(account_name)
        }
    }

    #[test]
    fn a_repository_outside_a_runtime_is_an_error() {
        let account_repository = AccountRepository::try_from(());

        let error = account_repository.err();

        assert!(error.is_some());
    }

    #[test]
    fn an_account_the_repository_adds_is_read_back_by_its_name() {
        let runtime = Builder::new_current_thread().build().unwrap();
        let account = fixture::account_factory();
        let account_name = account.identity().clone();
        let account_names = Identities::from_iter([account_name.clone()]);

        let aggregates = runtime.block_on(async {
            let account_repository = AccountRepository::try_from(()).unwrap();
            account_repository
                .try_add_aggregate(&account)
                .await
                .unwrap();
            account_repository
                .try_read_aggregates(&account_names)
                .await
                .unwrap()
        });

        assert_eq!(Vec::from_iter(aggregates), vec![account]);
    }

    #[test]
    fn an_account_change_yields_its_outcome_and_is_kept() {
        let runtime = Builder::new_current_thread().build().unwrap();
        let account = fixture::account_factory();
        let account_name = account.identity().clone();
        let amount = Amount::from(1250);
        let posting = fixture::Posting { amount };

        let outcome = runtime.block_on(async {
            let account_repository = AccountRepository::try_from(()).unwrap();
            account_repository
                .try_save_aggregate(&account)
                .await
                .unwrap();
            let dispatch = Dispatch::from((account_name.clone(), posting));
            account_repository
                .try_change_aggregate(dispatch)
                .await
                .unwrap()
        });

        assert_eq!(outcome, amount);
    }

    #[test]
    fn a_deleted_account_is_gone_from_the_repository() {
        let runtime = Builder::new_current_thread().build().unwrap();
        let account = fixture::account_factory();
        let account_name = account.identity().clone();

        let absence = runtime.block_on(async {
            let account_repository = AccountRepository::try_from(()).unwrap();
            account_repository
                .try_add_aggregate(&account)
                .await
                .unwrap();
            account_repository
                .try_delete_aggregate(&account_name)
                .await
                .unwrap();
            account_repository
                .try_read_aggregate(&account_name)
                .await
                .unwrap_err()
        });

        let identity = account_name;
        assert_eq!(absence, AccountRepositoryError::Absence { identity });
    }
}
