use crate::TermText;
use crate::vocabulary::term::definition;
use crate::vocabulary::term::spelling;
use stack_domain_driven_design_core::layer::{DomainLayer, Layer};
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TermError {
    Spelling {
        term_text: TermText,
        error: spelling::SpellingError,
    },
    Definition {
        term_text: TermText,
        error: definition::DefinitionError,
    },
}

impl Layer for TermError {
    type Layer = DomainLayer;
}

impl fmt::Display for TermError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Spelling { term_text, error } => {
                write!(formatter, "the term `{term_text}` is invalid: {error}")
            }
            Self::Definition { term_text, error } => {
                write!(formatter, "the term `{term_text}` is invalid: {error}")
            }
        }
    }
}

impl error::Error for TermError {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self {
            Self::Spelling { error, .. } => Some(error),
            Self::Definition { error, .. } => Some(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vocabulary::word;
    use std::error::Error as _;

    #[test]
    fn a_term_states_the_error_for_the_word_it_was_spelled_with_and_its_text() {
        const TERM_TEXT: TermText = {
            let spelling: &[&str] = &["clan tag"];
            let definition = "A tag of a clan.";
            TermText::new(spelling, definition)
        };
        let term_text = TERM_TEXT;
        let text_literal = "clan tag";
        let text = String::from(text_literal);
        let word_error = word::WordError::Word { text };
        let spelling_error = spelling::SpellingError::Word { error: word_error };
        let error = TermError::Spelling {
            term_text,
            error: spelling_error,
        };

        let error_text = error.to_string();

        let expectation = "the term `clan tag: A tag of a clan.` is invalid: `clan tag` is not a word";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_term_states_the_error_for_the_spelling_it_was_named_by_and_its_text() {
        const TERM_TEXT: TermText = {
            let spelling: &[&str] = &[];
            let definition = "A tag of a clan.";
            TermText::new(spelling, definition)
        };
        let term_text = TERM_TEXT;
        let spelling_error = spelling::SpellingError::Term;
        let error = TermError::Spelling {
            term_text,
            error: spelling_error,
        };

        let error_text = error.to_string();

        let expectation = "the term `: A tag of a clan.` is invalid: a term needs at least one word";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_term_states_the_error_for_the_definition_it_takes_and_its_text() {
        const TERM_TEXT: TermText = {
            let spelling: &[&str] = &["Treasure"];
            let definition = "   ";
            TermText::new(spelling, definition)
        };
        let term_text = TERM_TEXT;
        let text_literal = "   ";
        let text = String::from(text_literal);
        let definition_error = definition::DefinitionError::Definition { text };
        let error = TermError::Definition {
            term_text,
            error: definition_error,
        };

        let error_text = error.to_string();

        let expectation = "the term `Treasure:    ` is invalid: `   ` is not a definition";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_spelling_error_has_the_error_from_the_spelling_as_its_source() {
        const TERM_TEXT: TermText = {
            let spelling: &[&str] = &[];
            let definition = "A tag of a clan.";
            TermText::new(spelling, definition)
        };
        let term_text = TERM_TEXT;
        let spelling_error = spelling::SpellingError::Term;
        let error = TermError::Spelling {
            term_text,
            error: spelling_error,
        };

        let source = error.source();

        let source_text = source.map(ToString::to_string);
        let expectation_text = "a term needs at least one word";
        let text_expectation = String::from(expectation_text);
        let expectation = Some(text_expectation);
        assert_eq!(source_text, expectation);
    }

    #[test]
    fn a_definition_error_has_the_error_from_the_definition_as_its_source() {
        const TERM_TEXT: TermText = {
            let spelling: &[&str] = &["Treasure"];
            let definition = "   ";
            TermText::new(spelling, definition)
        };
        let term_text = TERM_TEXT;
        let text_literal = "   ";
        let text = String::from(text_literal);
        let definition_error = definition::DefinitionError::Definition { text };
        let error = TermError::Definition {
            term_text,
            error: definition_error,
        };

        let source = error.source();

        let source_text = source.map(ToString::to_string);
        let expectation_text = "`   ` is not a definition";
        let text_expectation = String::from(expectation_text);
        let expectation = Some(text_expectation);
        assert_eq!(source_text, expectation);
    }
}
