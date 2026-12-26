use gates_vocabulary_language_core_books::writer;
use gates_vocabulary_language_core_languages as languages;
use stack_domain_driven_design_core::layer::{ApplicationLayer, Layer};
use std::error;
use std::fmt;
use std::io;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum PressError {
    Writer { error: writer::WriterError },
    Book { path: PathBuf, kind: io::ErrorKind },
    Vocabulary { error: languages::LanguagesError },
}

impl Layer for PressError {
    type Layer = ApplicationLayer;
}

impl fmt::Display for PressError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Writer { error } => write!(formatter, "{error}"),
            Self::Book { path, kind } => {
                let path_text = path.display();
                write!(formatter, "[LANGUAGE] cannot write `{path_text}`: {kind}.")
            }
            Self::Vocabulary { error } => write!(formatter, "[LANGUAGE] {error}."),
        }
    }
}

impl error::Error for PressError {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self {
            Self::Writer { error } => Some(error),
            Self::Vocabulary { error } => Some(error),
            Self::Book { .. } => None,
        }
    }
}

impl From<writer::WriterError> for PressError {
    fn from(error: writer::WriterError) -> Self {
        Self::Writer { error }
    }
}

impl From<languages::LanguagesError> for PressError {
    fn from(error: languages::LanguagesError) -> Self {
        Self::Vocabulary { error }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error as _;

    #[test]
    fn a_writer_error_reads_as_the_writer_states_it_and_has_it_as_its_source() {
        let path_text = "crates/harbor/docs";
        let path = PathBuf::from(path_text);
        let kind = io::ErrorKind::PermissionDenied;
        let writer_error = writer::WriterError::Directory { path, kind };
        let writer_text = writer_error.to_string();
        let error = PressError::from(writer_error);

        let error_text = error.to_string();
        let source_text = error.source().map(ToString::to_string);

        let source_expectation = Some(writer_text.clone());
        assert_eq!(error_text, writer_text);
        assert_eq!(source_text, source_expectation);
    }

    #[test]
    fn a_book_whose_text_the_file_refuses_names_its_path_and_the_kind_and_has_no_source() {
        let path_text = "crates/harbor/docs/UBIQUITOUS_LANGUAGE.md";
        let path = PathBuf::from(path_text);
        let kind = io::ErrorKind::StorageFull;
        let error = PressError::Book { path, kind };

        let error_text = error.to_string();
        let source_text = error.source().map(ToString::to_string);

        let expectation = "[LANGUAGE] cannot write `crates/harbor/docs/UBIQUITOUS_LANGUAGE.md`: no storage space.";
        assert_eq!(error_text, expectation);
        assert_eq!(source_text, None);
    }

    #[test]
    fn a_vocabulary_error_reads_as_the_languages_error_and_has_it_as_its_source() {
        let path_text = "contexts/treasure";
        let path = PathBuf::from(path_text);
        let languages_error = languages::LanguagesError::Context { path };
        let languages_text = languages_error.to_string();
        let error = PressError::from(languages_error);

        let error_text = error.to_string();
        let source_text = error.source().map(ToString::to_string);

        let text_expectation = format!("[LANGUAGE] {languages_text}.");
        let source_expectation = Some(languages_text);
        assert_eq!(error_text, text_expectation);
        assert_eq!(source_text, source_expectation);
    }
}
