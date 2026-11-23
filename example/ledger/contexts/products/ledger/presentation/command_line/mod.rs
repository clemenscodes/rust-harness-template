use crate::domain::foreign_languages::standard_library::StandardLibrary;
use ::gates_vocabulary_language_core_foreign_name::ForeignName;
use ::gates_vocabulary_language_core_language::TermText;
use ::gates_vocabulary_language_core_languages::Error;
use ::gates_vocabulary_language_core_languages::contexts::Context;
use ::stack_domain_driven_design_core::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub(crate) struct ProductsLedgerPresentationCommandLineContext;

impl Layer for ProductsLedgerPresentationCommandLineContext {
    type Layer = DomainLayer;
}

impl ProductsLedgerPresentationCommandLineContext {
    const DIRECTORY_NAME: &'static str = "products/ledger/presentation/command_line";

    const TERM_TEXTS: &'static [TermText] = &[
        {
            let spelling: &[&str] = &["Products", "Ledger", "Presentation", "Command", "Line"];
            let definition = "The crate products_ledger_presentation_command_line, the command line of the ledger.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Account"];
            let definition = "The name of the account the command line posts to, as its argument.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Amount"];
            let definition = "The amount, in minor units, the command line posts, as its argument.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Arguments"];
            let definition = "The module of the arguments of the command line.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Ledger", "Arguments"];
            let definition = "The arguments of the command line of the ledger.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Balance"];
            let definition = "The balance of the account the command line prints.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Balance", "Outcome"];
            let definition = "The balance of the account, or the error that kept the program from it.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Posting", "Future"];
            let definition = "The future of the posting the ledger dispatches.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Program", "Error"];
            let definition = "Any error that ends the program with a failure.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Report"];
            let definition = "The stream the program prints the balance to.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Runtime"];
            let definition = "The runtime of tokio with many threads the program runs the ledger on.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Runtime", "Context"];
            let definition = "The context of the runtime of tokio the repository of the accounts starts in.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Runtime", "Outcome"];
            let definition = "The runtime of tokio, or the error that kept the program from starting it.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Post", "Amount"];
            let definition = "Post the amount to the account through the ledger and yield the balance.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Compose", "Balance"];
            let definition = "Start the runtime and compose the ledger to yield the balance.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Write", "Balance"];
            let definition = "Write the balance to the report or the error to the errors and yield the exit code.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Respond", "Exit", "Code"];
            let definition = "Respond to the arguments and yield the exit code of the program.";
            TermText::new(spelling, definition)
        },
    ];
}

impl TryFrom<ProductsLedgerPresentationCommandLineContext> for Context {
    type Error = Error;

    fn try_from(_: ProductsLedgerPresentationCommandLineContext) -> Result<Self, Self::Error> {
        let directory_name = ProductsLedgerPresentationCommandLineContext::DIRECTORY_NAME;
        let term_texts = ProductsLedgerPresentationCommandLineContext::TERM_TEXTS;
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
    fn every_definition_in_the_products_ledger_presentation_command_line_context_is_a_term() {
        let context = ProductsLedgerPresentationCommandLineContext;

        let outcome = Context::try_from(context);

        let error = outcome.err();
        let expectation = None;
        assert_eq!(error, expectation);
    }
}
