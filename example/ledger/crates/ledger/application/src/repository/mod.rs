use crate::posting::Posting;
use crate::record::AccountRecord;
use domain_driven_design_application::port::DrivenPort;

pub trait AccountRepository: DrivenPort {
    type RepositoryError;

    fn try_change_record(
        &self,
        posting: Posting,
    ) -> impl Future<Output = Result<AccountRecord, Self::RepositoryError>> + Send;
}
