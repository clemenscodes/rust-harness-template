use products_ledger_core_amount::Amount;
use stack_domain_driven_design_core::layer::{ApplicationLayer, Layer};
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

impl From<Amount> for Balance {
    fn from(amount: Amount) -> Self {
        let minor_unit_count = amount.minor_unit_count();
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
    fn a_balance_keeps_the_minor_units_in_its_amount_and_reads_as_them() {
        let amount = Amount::from(-1250);

        let balance = Balance::from(amount);

        assert_eq!(balance.minor_unit_count(), -1250);
        assert_eq!(balance.to_string(), "-1250");
    }
}
