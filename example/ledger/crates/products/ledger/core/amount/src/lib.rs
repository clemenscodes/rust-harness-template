use stack_domain_driven_design_core::layer::{DomainLayer, Layer};
use stack_domain_driven_design_core::value_object::ValueObject;
use std::fmt;
use std::ops::Add;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct Amount {
    minor_unit_count: i64,
}

impl Layer for Amount {
    type Layer = DomainLayer;
}

impl ValueObject for Amount {}

impl Amount {
    pub fn minor_unit_count(&self) -> i64 {
        self.minor_unit_count
    }
}

impl From<i64> for Amount {
    fn from(minor_unit_count: i64) -> Self {
        Self { minor_unit_count }
    }
}

impl Add for Amount {
    type Output = Self;

    fn add(self, addend: Self) -> Self::Output {
        let minor_unit_count = self.minor_unit_count + addend.minor_unit_count;
        Self { minor_unit_count }
    }
}

impl fmt::Display for Amount {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}", self.minor_unit_count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_amount_keeps_the_count_of_minor_units_it_is_made_of() {
        let minor_unit_count: i64 = 1250;

        let amount = Amount::from(minor_unit_count);

        assert_eq!(amount.minor_unit_count(), minor_unit_count);
    }

    #[test]
    fn two_amounts_add_up_to_the_sum_of_their_minor_units() {
        let amount = Amount::from(1250);
        let addend = Amount::from(-250);

        let sum = amount + addend;

        assert_eq!(sum, Amount::from(1000));
    }

    #[test]
    fn the_default_amount_is_zero() {
        let amount = Amount::default();

        let minor_unit_count = amount.minor_unit_count();

        assert_eq!(minor_unit_count, 0);
    }

    #[test]
    fn an_amount_reads_as_its_count_of_minor_units() {
        let amount = Amount::from(-75);

        let text = amount.to_string();

        assert_eq!(text, "-75");
    }
}
