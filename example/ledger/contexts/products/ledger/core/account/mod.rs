use crate::domain::foreign_languages::standard_library::StandardLibrary;
use ::gates_vocabulary_language_core_foreign_name::ForeignName;
use ::gates_vocabulary_language_core_language::TermText;
use ::gates_vocabulary_language_core_languages::Error;
use ::gates_vocabulary_language_core_languages::contexts::Context;
use ::stack_domain_driven_design_core::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub(crate) struct ProductsLedgerCoreAccountContext;

impl Layer for ProductsLedgerCoreAccountContext {
    type Layer = DomainLayer;
}

impl ProductsLedgerCoreAccountContext {
    const DIRECTORY_NAME: &'static str = "products/ledger/core/account";

    const TERM_TEXTS: &'static [TermText] = &[
        {
            let spelling: &[&str] = &["Products", "Ledger", "Core", "Account"];
            let definition = "The crate products_ledger_core_account, the account of a ledger.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Account"];
            let definition = "An account of a ledger: its name and its balance, the aggregate root the repository of the accounts keeps.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Account", "Name"];
            let definition = "The name of an account, which is its identity.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Name"];
            let definition = "The module of the name of an account.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Balance"];
            let definition = "The amount an account holds: the sum of every amount posted to it.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Post", "Amount"];
            let definition = "Add an amount to the balance of an account and return the account it makes.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Opened", "Account"];
            let definition = "An account just opened, with a balance of zero.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Posted", "Account"];
            let definition = "The account an amount was posted to, with its new balance.";
            TermText::new(spelling, definition)
        },
    ];
}

impl TryFrom<ProductsLedgerCoreAccountContext> for Context {
    type Error = Error;

    fn try_from(_: ProductsLedgerCoreAccountContext) -> Result<Self, Self::Error> {
        let directory_name = ProductsLedgerCoreAccountContext::DIRECTORY_NAME;
        let term_texts = ProductsLedgerCoreAccountContext::TERM_TEXTS;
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
    fn every_definition_of_the_products_ledger_core_account_context_is_a_term() {
        let context = ProductsLedgerCoreAccountContext;

        let outcome = Context::try_from(context);

        let error = outcome.err();
        let expectation = None;
        assert_eq!(error, expectation);
    }
}
