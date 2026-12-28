use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use ledger_application::posting::Posting;
use ledger_application::record::AccountRecord;
use std::collections::BTreeMap;
use tokio::sync::oneshot;

#[derive(Debug)]
pub(crate) struct Request {
    posting: Posting,
    response_sender: oneshot::Sender<AccountRecord>,
}

impl Layer for Request {
    type Layer = InfrastructureLayer;
}

impl From<(Posting, oneshot::Sender<AccountRecord>)> for Request {
    fn from((posting, response_sender): (Posting, oneshot::Sender<AccountRecord>)) -> Self {
        Self {
            posting,
            response_sender,
        }
    }
}

impl Request {
    pub(crate) fn change_records(self, account_records: &mut BTreeMap<String, AccountRecord>) {
        let Self {
            posting,
            response_sender,
        } = self;
        let account_name = String::from(posting.account_name());
        let stored_record = account_records.remove(&account_name);
        let account_record = posting.change_record(stored_record);
        account_records.insert(account_name, account_record.clone());
        if response_sender.send(account_record).is_err() {
            eprintln!("the requester stopped waiting for its account");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_request_nobody_waits_for_is_stored_all_the_same() {
        let posting = Posting::from((String::from("cash"), 1250));
        let (response_sender, response_receiver) = oneshot::channel();
        let request = Request::from((posting, response_sender));
        let mut account_records = BTreeMap::new();
        drop(response_receiver);

        request.change_records(&mut account_records);

        let account_record = AccountRecord::from((String::from("cash"), 1250));
        assert_eq!(account_records.get("cash"), Some(&account_record));
    }
}
