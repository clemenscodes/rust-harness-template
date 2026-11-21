use stack_domain_driven_design_core::layer::DomainLayer;
use stack_domain_driven_design_core::layer::Layer;
use stack_domain_driven_design_core::value_object::ValueObject;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub struct Quantity {
    unit_count: u32,
}

impl From<u32> for Quantity {
    fn from(unit_count: u32) -> Self {
        Self { unit_count }
    }
}

impl Layer for Quantity {
    type Layer = DomainLayer;
}

impl ValueObject for Quantity {}

impl Quantity {
    pub fn unit_count(&self) -> u32 {
        self.unit_count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_quantity_keeps_the_unit_count_it_is_made_of() {
        let expectation: u32 = 3;

        let quantity = Quantity::from(expectation);

        let unit_count = quantity.unit_count();
        assert_eq!(unit_count, expectation);
    }
}
