use crate::domain::foreign_languages::standard_library::StandardLibrary;
use ::gates_vocabulary_language_core_foreign_name::ForeignName;
use ::gates_vocabulary_language_core_language::TermText;
use ::gates_vocabulary_language_core_languages::Error;
use ::gates_vocabulary_language_core_languages::contexts::Context;
use ::stack_domain_driven_design_core::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub(crate) struct ProductsLedgerAdapterAccountRepositoryMemoryContext;

impl Layer for ProductsLedgerAdapterAccountRepositoryMemoryContext {
    type Layer = DomainLayer;
}

impl ProductsLedgerAdapterAccountRepositoryMemoryContext {
    const DIRECTORY_NAME: &'static str = "products/ledger/adapter/account_repository/memory";

    const TERM_TEXTS: &'static [TermText] = &[
        {
            let spelling: &[&str] = &[
                "Products",
                "Ledger",
                "Adapter",
                "Account",
                "Repository",
                "Memory",
            ];
            let definition = "The crate products_ledger_adapter_account_repository_memory, the repository of the accounts of the ledger in memory.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Account", "Names"];
            let definition = "The names of the accounts a request reads.";
            TermText::new(spelling, definition)
        },
    ];
}

impl TryFrom<ProductsLedgerAdapterAccountRepositoryMemoryContext> for Context {
    type Error = Error;

    fn try_from(
        _: ProductsLedgerAdapterAccountRepositoryMemoryContext,
    ) -> Result<Self, Self::Error> {
        let directory_name = ProductsLedgerAdapterAccountRepositoryMemoryContext::DIRECTORY_NAME;
        let term_texts = ProductsLedgerAdapterAccountRepositoryMemoryContext::TERM_TEXTS;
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
    fn every_definition_in_the_products_ledger_adapter_account_repository_memory_context_is_a_term()
    {
        let context = ProductsLedgerAdapterAccountRepositoryMemoryContext;

        let outcome = Context::try_from(context);

        let error = outcome.err();
        let expectation = None;
        assert_eq!(error, expectation);
    }
}
