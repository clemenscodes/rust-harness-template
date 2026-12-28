use domain_driven_design_application::entity::Entity;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use ledger_core_account::Account;
use ledger_core_account::name::AccountName;
use ledger_core_amount::Amount;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AccountRecord {
    account_name: String,
    minor_unit_count: i64,
}

impl Layer for AccountRecord {
    type Layer = ApplicationLayer;
}

impl AccountRecord {
    pub fn account_name(&self) -> &str {
        &self.account_name
    }

    pub fn minor_unit_count(&self) -> i64 {
        self.minor_unit_count
    }
}

impl From<(String, i64)> for AccountRecord {
    fn from((account_name, minor_unit_count): (String, i64)) -> Self {
        Self {
            account_name,
            minor_unit_count,
        }
    }
}

impl From<&Account> for AccountRecord {
    fn from(account: &Account) -> Self {
        let account_name = account.identity().to_string();
        let minor_unit_count = account.balance().minor_unit_count();
        Self {
            account_name,
            minor_unit_count,
        }
    }
}

impl From<AccountRecord> for Account {
    fn from(account_record: AccountRecord) -> Self {
        let AccountRecord {
            account_name,
            minor_unit_count,
        } = account_record;
        let opened_account = Account::from(AccountName::from(account_name));
        opened_account.post_amount(Amount::from(minor_unit_count))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_becomes_the_account_it_was_made_from() {
        let account_record = AccountRecord::from((String::from("cash"), -1250));

        let account = Account::from(account_record.clone());

        assert_eq!(AccountRecord::from(&account), account_record);
        assert_eq!(account_record.account_name(), "cash");
        assert_eq!(account_record.minor_unit_count(), -1250);
    }
}
