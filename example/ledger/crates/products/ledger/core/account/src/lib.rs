pub mod name;

use name::AccountName;
use products_ledger_core_amount::Amount;
use stack_domain_driven_design_core::aggregate_root::AggregateRoot;
use stack_domain_driven_design_core::entity::Entity;
use stack_domain_driven_design_core::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Account {
    account_name: AccountName,
    balance: Amount,
}

impl Layer for Account {
    type Layer = DomainLayer;
}

impl Entity for Account {
    type Identity = AccountName;

    fn identity(&self) -> &Self::Identity {
        &self.account_name
    }
}

impl AggregateRoot for Account {}

impl Account {
    pub fn balance(&self) -> Amount {
        self.balance
    }

    pub fn post_amount(self, amount: Amount) -> Self {
        let Self {
            account_name,
            balance,
        } = self;
        let sum = balance + amount;
        Self {
            account_name,
            balance: sum,
        }
    }
}

impl From<AccountName> for Account {
    fn from(account_name: AccountName) -> Self {
        let balance = Amount::default();
        Self {
            account_name,
            balance,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_account_is_named_by_its_name_and_starts_with_a_zero_balance() {
        let account_name = AccountName::from(String::from("cash"));

        let account = Account::from(account_name.clone());

        assert_eq!(account.identity(), &account_name);
        assert_eq!(account.balance(), Amount::default());
    }

    #[test]
    fn an_amount_posted_to_an_account_adds_to_its_balance() {
        let account_name = AccountName::from(String::from("cash"));
        let opened_account = Account::from(account_name);
        let amount = Amount::from(1250);
        let addend = Amount::from(-250);

        let posted_account = opened_account.post_amount(amount).post_amount(addend);

        assert_eq!(posted_account.balance(), Amount::from(1000));
    }
}
