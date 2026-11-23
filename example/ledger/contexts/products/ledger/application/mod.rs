use crate::domain::foreign_languages::standard_library::StandardLibrary;
use ::gates_vocabulary_language_core_foreign_name::ForeignName;
use ::gates_vocabulary_language_core_language::TermText;
use ::gates_vocabulary_language_core_languages::Error;
use ::gates_vocabulary_language_core_languages::contexts::Context;
use ::stack_domain_driven_design_core::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub(crate) struct ProductsLedgerApplicationContext;

impl Layer for ProductsLedgerApplicationContext {
    type Layer = DomainLayer;
}

impl ProductsLedgerApplicationContext {
    const DIRECTORY_NAME: &'static str = "products/ledger/application";

    const TERM_TEXTS: &'static [TermText] = &[
        {
            let spelling: &[&str] = &["Products", "Ledger", "Application"];
            let definition = "The crate products_ledger_application, the use cases of the ledger.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Ledger"];
            let definition = "The application service of the ledger, which posts amounts to accounts.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Ledger", "Error"];
            let definition = "The error of the ledger over a repository of the accounts.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Posting"];
            let definition = "The command that posts an amount to the account of a name.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Account", "Repository"];
            let definition = "The driven port that keeps the accounts of the ledger.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Account", "Repository", "Type"];
            let definition = "The type of the adapter that fills the repository of the accounts.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Account", "Presence"];
            let definition = "Whether the repository keeps the account of a name.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Open", "Account"];
            let definition = "Add a new account of a name to the repository where it keeps none.";
            TermText::new(spelling, definition)
        },
    ];
}

impl TryFrom<ProductsLedgerApplicationContext> for Context {
    type Error = Error;

    fn try_from(_: ProductsLedgerApplicationContext) -> Result<Self, Self::Error> {
        let directory_name = ProductsLedgerApplicationContext::DIRECTORY_NAME;
        let term_texts = ProductsLedgerApplicationContext::TERM_TEXTS;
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
    fn every_definition_in_the_products_ledger_application_context_is_a_term() {
        let context = ProductsLedgerApplicationContext;

        let outcome = Context::try_from(context);

        let error = outcome.err();
        let expectation = None;
        assert_eq!(error, expectation);
    }
}
