mod error;
mod request;

pub use error::ActorAbsence;

use domain_driven_design_application::adapter::Adapter;
use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use domain_driven_design_application::port::{DrivenPort, Port};
use ledger_application::posting::Posting;
use ledger_application::record::AccountRecord;
use ledger_application::repository;
use request::Request;
use std::collections::BTreeMap;
use tokio::runtime::{Handle, TryCurrentError};
use tokio::sync::{mpsc, oneshot};

#[derive(Clone, Debug)]
pub struct AccountRepository {
    request_sender: mpsc::Sender<Request>,
}

impl Layer for AccountRepository {
    type Layer = InfrastructureLayer;
}

impl Adapter for AccountRepository {}

impl Port for AccountRepository {}

impl DrivenPort for AccountRepository {}

impl AccountRepository {
    const REQUEST_CAPACITY: usize = 8;
}

impl TryFrom<()> for AccountRepository {
    type Error = TryCurrentError;

    fn try_from(_: ()) -> Result<Self, Self::Error> {
        let runtime = Handle::try_current()?;
        let (request_sender, mut request_receiver) = mpsc::channel(Self::REQUEST_CAPACITY);
        let actor = async move {
            let mut account_records = BTreeMap::new();
            while let Some(request) = request_receiver.recv().await {
                let account_request: Request = request;
                account_request.change_records(&mut account_records);
            }
        };
        drop(runtime.spawn(actor));
        Ok(Self { request_sender })
    }
}

impl repository::AccountRepository for AccountRepository {
    type RepositoryError = ActorAbsence;

    async fn try_change_record(&self, posting: Posting) -> Result<AccountRecord, ActorAbsence> {
        let Self { request_sender } = self;
        let (response_sender, response_receiver) = oneshot::channel();
        let request = Request::from((posting, response_sender));
        let request_outcome = request_sender.send(request).await.map_err(|_| ActorAbsence);
        let response = response_receiver.await.map_err(|_| ActorAbsence);
        request_outcome.and(response)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ledger_application::repository::AccountRepository as AccountRepositoryPort;
    use tokio::runtime::Builder;
    use tokio::task::yield_now;

    #[test]
    fn a_repository_outside_a_runtime_is_an_error() {
        let account_repository = AccountRepository::try_from(());

        assert!(account_repository.is_err());
    }

    #[test]
    fn postings_to_one_account_add_up_to_its_balance() {
        let runtime = Builder::new_current_thread().build().unwrap();
        let posting = Posting::from((String::from("cash"), 1250));

        let account_record = runtime.block_on(async {
            let account_repository = AccountRepository::try_from(()).unwrap();
            let posting_outcome = account_repository.try_change_record(posting.clone()).await;
            posting_outcome.unwrap();
            let account_record = account_repository.try_change_record(posting).await.unwrap();
            drop(account_repository);
            yield_now().await;
            account_record
        });

        let expectation = AccountRecord::from((String::from("cash"), 2500));
        assert_eq!(account_record, expectation);
    }

    #[test]
    fn a_repository_whose_runtime_has_ended_is_an_error() {
        let actor_runtime = Builder::new_current_thread().build().unwrap();
        let account_repository = actor_runtime
            .block_on(async { AccountRepository::try_from(()) })
            .unwrap();
        drop(actor_runtime);
        let runtime = Builder::new_current_thread().build().unwrap();
        let posting = Posting::from((String::from("cash"), 1250));

        let outcome = runtime.block_on(account_repository.try_change_record(posting));

        assert_eq!(outcome, Err(ActorAbsence));
    }
}
