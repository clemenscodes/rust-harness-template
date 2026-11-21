use products_ledger_core_account::Account;
use products_ledger_core_account::name::AccountName;
use products_ledger_core_amount::Amount;
use stack_domain_driven_design_core::change::Change;
use stack_domain_driven_design_core::command::Command;
use stack_domain_driven_design_core::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Posting {
    account_name: AccountName,
    amount: Amount,
}

impl Layer for Posting {
    type Layer = ApplicationLayer;
}

impl Posting {
    pub(crate) fn account_name(&self) -> &AccountName {
        &self.account_name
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

impl Command<Account> for Posting {
    type Outcome = Amount;

    fn change_aggregate(self, account: Account) -> Change<Account, Self::Outcome> {
        let Self { amount, .. } = self;
        let posted_account = account.post_amount(amount);
        let balance = posted_account.balance();
        Change::from((posted_account, balance))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_posting_adds_its_amount_to_the_account_and_yields_the_new_balance() {
        let account_name = AccountName::from(String::from("cash"));
        let account = Account::from(account_name.clone());
        let posting = Posting::from((String::from("cash"), 1250));

        let change = posting.clone().change_aggregate(account);

        assert_eq!(posting.account_name(), &account_name);
        assert_eq!(change.aggregate().balance(), Amount::from(1250));
        assert_eq!(change.outcome(), Amount::from(1250));
    }
}
