use stack_domain_driven_design_core::layer::{ApplicationLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub enum TokenScope {
    #[default]
    ProductionCode,
    SourceText,
}

impl Layer for TokenScope {
    type Layer = ApplicationLayer;
}
