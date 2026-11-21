use crate::domain::foreign_languages::standard_library::StandardLibrary;
use ::gates_vocabulary_language_core_foreign_name::ForeignName;
use ::gates_vocabulary_language_core_language::TermText;
use ::gates_vocabulary_language_core_languages::Error;
use ::gates_vocabulary_language_core_languages::contexts::Context;
use ::stack_domain_driven_design_core::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub(crate) struct ProductsLedgerCoreAmountContext;

impl Layer for ProductsLedgerCoreAmountContext {
    type Layer = DomainLayer;
}

impl ProductsLedgerCoreAmountContext {
    const DIRECTORY_NAME: &'static str = "products/ledger/core/amount";

    const TERM_TEXTS: &'static [TermText] = &[
        {
            let spelling: &[&str] = &["Products", "Ledger", "Core", "Amount"];
            let definition = "The crate products_ledger_core_amount, the amount of money a ledger counts.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Amount"];
            let definition = "A signed sum of money in the minor units of its currency; a negative amount is a withdrawal.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Minor", "Unit", "Count"];
            let definition = "The count of the minor units of a currency, such as cents, an amount holds.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Addend"];
            let definition = "The amount added to another amount.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Sum"];
            let definition = "The amount two amounts add up to.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Text"];
            let definition = "The text a value reads as, such as the text of the name of an account.";
            TermText::new(spelling, definition)
        },
    ];
}

impl TryFrom<ProductsLedgerCoreAmountContext> for Context {
    type Error = Error;

    fn try_from(_: ProductsLedgerCoreAmountContext) -> Result<Self, Self::Error> {
        let directory_name = ProductsLedgerCoreAmountContext::DIRECTORY_NAME;
        let term_texts = ProductsLedgerCoreAmountContext::TERM_TEXTS;
        let standard_library_name = StandardLibrary::NAME;
        let foreign_name = ForeignName::from(standard_library_name);
        let foreign_names = vec![foreign_name];
        Self::try_from((directory_name, term_texts, foreign_names))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_definition_of_the_products_ledger_core_amount_context_is_a_term() {
        let context = ProductsLedgerCoreAmountContext;

        let outcome = Context::try_from(context);

        let error = outcome.err();
        let expectation = None;
        assert_eq!(error, expectation);
    }
}
