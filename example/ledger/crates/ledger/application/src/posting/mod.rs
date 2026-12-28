use crate::record::AccountRecord;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use ledger_core_account::Account;
use ledger_core_account::name::AccountName;
use ledger_core_amount::Amount;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Posting {
    account_name: AccountName,
    amount: Amount,
}

impl Layer for Posting {
    type Layer = ApplicationLayer;
}

impl Posting {
    pub fn account_name(&self) -> &str {
        self.account_name.text()
    }

    pub fn change_record(self, account_record: Option<AccountRecord>) -> AccountRecord {
        let Self {
            account_name,
            amount,
        } = self;
        let account = match account_record {
            Some(stored_record) => Account::from(stored_record),
            None => Account::from(account_name),
        };
        let posted_account = account.post_amount(amount);
        AccountRecord::from(&posted_account)
    }
}

impl From<(String, i64)> for Posting {
    fn from((text, minor_unit_count): (String, i64)) -> Self {
        let account_name = AccountName::from(text);
        let amount = Amount::from(minor_unit_count);
        Self {
            account_name,
            amount,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_posting_opens_the_account_that_has_no_record() {
        let posting = Posting::from((String::from("cash"), 1250));
        assert_eq!(posting.account_name(), "cash");

        let account_record = posting.change_record(None);

        let expectation = AccountRecord::from((String::from("cash"), 1250));
        assert_eq!(account_record, expectation);
    }

    #[test]
    fn a_posting_adds_its_amount_to_the_recorded_balance() {
        let posting = Posting::from((String::from("cash"), -250));
        let stored_record = AccountRecord::from((String::from("cash"), 1250));

        let account_record = posting.change_record(Some(stored_record));

        let expectation = AccountRecord::from((String::from("cash"), 1000));
        assert_eq!(account_record, expectation);
    }
}
