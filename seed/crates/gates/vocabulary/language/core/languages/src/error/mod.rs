use gates_vocabulary_language_core_language as language;
use stack_domain_driven_design_core::layer::{DomainLayer, Layer};
use std::error;
use std::fmt;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum LanguagesError {
    Language { error: language::LanguageError },
    Context { path: PathBuf },
}

impl Layer for LanguagesError {
    type Layer = DomainLayer;
}

impl fmt::Display for LanguagesError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Language { error } => write!(formatter, "{error}"),
            Self::Context { path } => {
                let path_text = path.display();
                write!(formatter, "`{path_text}` is not the directory of a context")
            }
        }
    }
}

impl error::Error for LanguagesError {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self {
            Self::Language { error } => Some(error),
            Self::Context { .. } => None,
        }
    }
}

impl From<language::LanguageError> for LanguagesError {
    fn from(error: language::LanguageError) -> Self {
        Self::Language { error }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error as _;

    #[test]
    fn a_path_that_is_no_context_directory_is_named_in_the_error() {
        let path_text = "crates/nowhere";
        let path = PathBuf::from(path_text);
        let error = LanguagesError::Context { path };

        let error_text = error.to_string();

        let expectation = "`crates/nowhere` is not the directory of a context";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn languages_state_the_error_from_a_language() {
        const TERM_TEXT: language::TermText = {
            let spelling: &[&str] = &["Treasure"];
            let definition = "A thing.";
            language::TermText::new(spelling, definition)
        };
        let term_text = TERM_TEXT;
        let language_error = language::LanguageError::Redefinition { term_text };
        let error = LanguagesError::from(language_error);

        let error_text = error.to_string();

        let expectation = "the term `Treasure: A thing.` is defined twice";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn the_source_for_a_language_error_is_that_language_error() {
        const TERM_TEXT: language::TermText = {
            let spelling: &[&str] = &["Treasure"];
            let definition = "A thing.";
            language::TermText::new(spelling, definition)
        };
        let term_text = TERM_TEXT;
        let language_error = language::LanguageError::Redefinition { term_text };
        let error = LanguagesError::from(language_error);

        let source = error.source();

        let source_text = source.map(ToString::to_string);
        let expectation_text = "the term `Treasure: A thing.` is defined twice";
        let text_expectation = String::from(expectation_text);
        let expectation = Some(text_expectation);
        assert_eq!(source_text, expectation);
    }

    #[test]
    fn a_context_error_has_no_source() {
        let path_text = "crates/nowhere";
        let path = PathBuf::from(path_text);
        let error = LanguagesError::Context { path };

        let source = error.source();

        let source_text = source.map(ToString::to_string);
        let expectation = None;
        assert_eq!(source_text, expectation);
    }
}
