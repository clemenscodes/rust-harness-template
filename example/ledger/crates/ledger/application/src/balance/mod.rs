use crate::record::AccountRecord;
use domain_driven_design_application::layer::{ApplicationLayer, Layer};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub struct Balance {
    minor_unit_count: i64,
}

impl Layer for Balance {
    type Layer = ApplicationLayer;
}

impl Balance {
    pub fn minor_unit_count(&self) -> i64 {
        self.minor_unit_count
    }
}

impl From<&AccountRecord> for Balance {
    fn from(account_record: &AccountRecord) -> Self {
        let minor_unit_count = account_record.minor_unit_count();
        Self { minor_unit_count }
    }
}

impl fmt::Display for Balance {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.minor_unit_count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_balance_contains_the_minor_units_of_its_record_and_reads_as_them() {
        let account_record = AccountRecord::from((String::from("cash"), -1250));

        let balance = Balance::from(&account_record);

        assert_eq!(balance.minor_unit_count(), -1250);
        assert_eq!(balance.to_string(), "-1250");
    }
}
