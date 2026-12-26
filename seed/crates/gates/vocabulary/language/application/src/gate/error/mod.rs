use gates_vocabulary_language_core_dependencies::decoder;
use gates_vocabulary_language_core_language::defects::Defects;
use gates_vocabulary_language_core_language::parser;
use gates_vocabulary_language_core_language::reader;
use gates_vocabulary_language_core_language::{UnknownVocabulary, UnusedTerms};
use gates_vocabulary_language_core_languages as languages;
use stack_domain_driven_design_core::layer::{ApplicationLayer, Layer};
use std::error;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum GateError {
    Reader {
        error: reader::ReaderError,
    },
    File {
        path: PathBuf,
        kind: io::ErrorKind,
    },
    Manifest {
        path: PathBuf,
        error: decoder::DecoderError,
    },
    Syntax {
        path: PathBuf,
        error: parser::ParserError,
    },
    Language {
        path: PathBuf,
        unknown_vocabulary: UnknownVocabulary,
        defects: Defects,
    },
    Terms {
        path: PathBuf,
        unused_terms: UnusedTerms,
    },
    SourceAbsence {
        path: PathBuf,
    },
    Vocabulary {
        error: languages::LanguagesError,
    },
}

impl Layer for GateError {
    type Layer = ApplicationLayer;
}

impl GateError {
    const LINE_SEPARATOR: &'static str = "\n";

    fn try_write_file_error(
        formatter: &mut fmt::Formatter<'_>,
        path: &Path,
        kind: io::ErrorKind,
    ) -> fmt::Result {
        let path_text = path.display();
        write!(formatter, "[LANGUAGE] cannot read `{path_text}`: {kind}.")
    }

    fn try_write_manifest_error(
        formatter: &mut fmt::Formatter<'_>,
        path: &Path,
        error: &decoder::DecoderError,
    ) -> fmt::Result {
        let path_text = path.display();
        write!(
            formatter,
            "[LANGUAGE] `{path_text}` is not a valid crate manifest: {error}."
        )
    }

    fn try_write_syntax_error(
        formatter: &mut fmt::Formatter<'_>,
        path: &Path,
        error: &parser::ParserError,
    ) -> fmt::Result {
        let path_text = path.display();
        write!(formatter, "[LANGUAGE] {path_text}:{error}.")
    }

    fn try_write_language_error(
        formatter: &mut fmt::Formatter<'_>,
        path: &Path,
        unknown_vocabulary: &UnknownVocabulary,
        defects: &Defects,
    ) -> fmt::Result {
        let path_text = path.display();
        let occurrence_line = |occurrence| {
            format!(
                "[LANGUAGE] {path_text}:{occurrence} is not made of words of this crate's vocabulary."
            )
        };
        let defect_line = |defect| format!("[LANGUAGE] {path_text}:{defect}.");
        let occurrence_lines = unknown_vocabulary.into_iter().map(occurrence_line);
        let defect_lines = defects.into_iter().map(defect_line);
        let error_lines: Vec<String> = occurrence_lines.chain(defect_lines).collect();
        let error_text = error_lines.join(Self::LINE_SEPARATOR);
        write!(formatter, "{error_text}")
    }

    fn try_write_terms_error(
        formatter: &mut fmt::Formatter<'_>,
        path: &Path,
        unused_terms: &UnusedTerms,
    ) -> fmt::Result {
        let path_text = path.display();
        let spelling_line = |spelling| {
            format!(
                "[LANGUAGE] `{path_text}` defines the term `{spelling}`, but no package name and no identifier in production code uses it."
            )
        };
        let error_lines: Vec<String> = unused_terms.into_iter().map(spelling_line).collect();
        let error_text = error_lines.join(Self::LINE_SEPARATOR);
        write!(formatter, "{error_text}")
    }

    fn try_write_source_absence(formatter: &mut fmt::Formatter<'_>, path: &Path) -> fmt::Result {
        let path_text = path.display();
        write!(
            formatter,
            "[LANGUAGE] there is no Rust source under `{path_text}`."
        )
    }
}

impl fmt::Display for GateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Reader { error } => write!(formatter, "{error}"),
            Self::File { path, kind } => Self::try_write_file_error(formatter, path, *kind),
            Self::Manifest { path, error } => {
                Self::try_write_manifest_error(formatter, path, error)
            }
            Self::Syntax { path, error } => Self::try_write_syntax_error(formatter, path, error),
            Self::Language {
                path,
                unknown_vocabulary,
                defects,
            } => Self::try_write_language_error(formatter, path, unknown_vocabulary, defects),
            Self::Terms { path, unused_terms } => {
                Self::try_write_terms_error(formatter, path, unused_terms)
            }
            Self::SourceAbsence { path } => Self::try_write_source_absence(formatter, path),
            Self::Vocabulary { error } => write!(formatter, "[LANGUAGE] {error}."),
        }
    }
}

impl error::Error for GateError {
    fn source(&self) -> Option<&(dyn error::Error + 'static)> {
        match self {
            Self::Reader { error } => Some(error),
            Self::Manifest { error, .. } => Some(error),
            Self::Syntax { error, .. } => Some(error),
            Self::Vocabulary { error } => Some(error),
            Self::File { .. }
            | Self::Language { .. }
            | Self::Terms { .. }
            | Self::SourceAbsence { .. } => None,
        }
    }
}

impl From<reader::ReaderError> for GateError {
    fn from(error: reader::ReaderError) -> Self {
        Self::Reader { error }
    }
}

impl From<languages::LanguagesError> for GateError {
    fn from(error: languages::LanguagesError) -> Self {
        Self::Vocabulary { error }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::tests::fixture as source_fixture;
    use gates_vocabulary_language_core_foreign_name::ForeignName;
    use gates_vocabulary_language_core_language::Language;
    use gates_vocabulary_language_core_language::defects::defect::Defect;
    use std::error::Error as _;

    #[test]
    fn a_reader_error_reads_as_the_reader_states_it_and_has_it_as_its_source() {
        let path_text = "crates/harbor/src";
        let path = PathBuf::from(path_text);
        let kind = io::ErrorKind::PermissionDenied;
        let reader_error = reader::ReaderError::Directory { path, kind };
        let reader_text = reader_error.to_string();
        let error = GateError::from(reader_error);

        let error_text = error.to_string();
        let source_text = error.source().map(ToString::to_string);

        let source_expectation = Some(reader_text.clone());
        assert_eq!(error_text, reader_text);
        assert_eq!(source_text, source_expectation);
    }

    #[test]
    fn a_file_that_could_not_be_read_names_the_path_and_the_kind_and_has_no_source() {
        let path_text = "crates/harbor/src/lib.rs";
        let path = PathBuf::from(path_text);
        let kind = io::ErrorKind::InvalidData;
        let error = GateError::File { path, kind };

        let error_text = error.to_string();
        let source_text = error.source().map(ToString::to_string);

        let expectation = "[LANGUAGE] cannot read `crates/harbor/src/lib.rs`: invalid data.";
        assert_eq!(error_text, expectation);
        assert_eq!(source_text, None);
    }

    #[test]
    fn a_manifest_that_could_not_be_decoded_names_the_path_and_has_the_decoder_error_as_its_source()
    {
        let path_text = "crates/harbor/Cargo.toml";
        let path = PathBuf::from(path_text);
        let foreign_name = ForeignName::from("port");
        let decoder_error = decoder::DecoderError::Path { foreign_name };
        let error = GateError::Manifest {
            path,
            error: decoder_error,
        };

        let error_text = error.to_string();
        let source_text = error.source().map(ToString::to_string);

        let expectation = "[LANGUAGE] `crates/harbor/Cargo.toml` is not a valid crate manifest: the path of the dependency `port` is not a string.";
        let source_expectation = Some(String::from(
            "the path of the dependency `port` is not a string",
        ));
        assert_eq!(error_text, expectation);
        assert_eq!(source_text, source_expectation);
    }

    #[test]
    fn a_source_the_parser_refuses_names_the_path_and_has_the_parser_error_as_its_source() {
        let path_text = "crates/harbor/src/lib.rs";
        let path = PathBuf::from(path_text);
        let line: usize = 1;
        let column: usize = 4;
        let foreign_message = String::from("expected `;`");
        let parser_error = parser::ParserError::Syntax {
            line,
            column,
            foreign_message,
        };
        let error = GateError::Syntax {
            path,
            error: parser_error,
        };

        let error_text = error.to_string();
        let source_text = error.source().map(ToString::to_string);

        let expectation = "[LANGUAGE] crates/harbor/src/lib.rs:1:4: the source is not valid Rust: expected `;`.";
        let source_expectation = Some(String::from(
            "1:4: the source is not valid Rust: expected `;`",
        ));
        assert_eq!(error_text, expectation);
        assert_eq!(source_text, source_expectation);
    }

    #[test]
    fn a_source_that_writes_unknown_words_names_the_path_the_line_and_the_column_for_each() {
        let path_text = "crates/harbor/src/lib.rs";
        let path = PathBuf::from(path_text);
        let language = Language::default();
        let identifier_texts: &[&str] = &["helper", "JsonReport"];
        let source = source_fixture::identifier_source_factory(identifier_texts);
        let production_code = source.production_code();
        let vocabulary = language.vocabulary();
        let unknown_vocabulary = vocabulary.select_unknown_vocabulary(production_code);
        let defects = Defects::default();
        let error = GateError::Language {
            path,
            unknown_vocabulary,
            defects,
        };

        let error_text = error.to_string();

        let expectation = r#"[LANGUAGE] crates/harbor/src/lib.rs:1:1: `helper` is not made of words of this crate's vocabulary.
[LANGUAGE] crates/harbor/src/lib.rs:1:2: `JsonReport` is not made of words of this crate's vocabulary."#;
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_source_with_defects_names_the_path_the_line_and_the_column_for_each() {
        let path_text = "crates/harbor/src/lib.rs";
        let path = PathBuf::from(path_text);
        let unknown_vocabulary = UnknownVocabulary::default();
        let line: usize = 2;
        let column: usize = 1;
        let comment = Defect::Comment { line, column };
        let test_attribute = Defect::TestAttribute { line, column };
        let defect_list = [comment, test_attribute];
        let defects = defect_list.into_iter().collect();
        let error = GateError::Language {
            path,
            unknown_vocabulary,
            defects,
        };

        let error_text = error.to_string();

        let expectation = r#"[LANGUAGE] crates/harbor/src/lib.rs:2:1: the test attribute does not open the `tests` module at the bottom of the source.
[LANGUAGE] crates/harbor/src/lib.rs:2:1: the `doc` attribute is a comment, and code must not contain comments."#;
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_language_error_has_no_source() {
        let path_text = "crates/harbor/src/lib.rs";
        let path = PathBuf::from(path_text);
        let unknown_vocabulary = UnknownVocabulary::default();
        let defects = Defects::default();
        let error = GateError::Language {
            path,
            unknown_vocabulary,
            defects,
        };

        let source = error.source();

        let source_text = source.map(ToString::to_string);
        let expectation = None;
        assert_eq!(source_text, expectation);
    }

    #[test]
    fn an_error_about_unused_terms_has_no_source() {
        let path_text = "crates/harbor";
        let path = PathBuf::from(path_text);
        let unused_terms = UnusedTerms::default();
        let error = GateError::Terms { path, unused_terms };

        let source = error.source();

        let source_text = source.map(ToString::to_string);
        let expectation = None;
        assert_eq!(source_text, expectation);
    }

    #[test]
    fn a_directory_without_a_source_names_its_path() {
        let path_text = "crates/harbor";
        let path = PathBuf::from(path_text);
        let error = GateError::SourceAbsence { path };

        let error_text = error.to_string();

        let expectation = "[LANGUAGE] there is no Rust source under `crates/harbor`.";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_source_absence_error_has_no_source() {
        let path_text = "crates/harbor";
        let path = PathBuf::from(path_text);
        let error = GateError::SourceAbsence { path };

        let source = error.source();

        let source_text = source.map(ToString::to_string);
        let expectation = None;
        assert_eq!(source_text, expectation);
    }

    #[test]
    fn a_vocabulary_error_reads_as_the_languages_error_and_has_it_as_its_source() {
        let path_text = "contexts/treasure";
        let path = PathBuf::from(path_text);
        let languages_error = languages::LanguagesError::Context { path };
        let languages_text = languages_error.to_string();
        let error = GateError::from(languages_error);

        let error_text = error.to_string();
        let source_text = error.source().map(ToString::to_string);

        let text_expectation = format!("[LANGUAGE] {languages_text}.");
        let source_expectation = Some(languages_text);
        assert_eq!(error_text, text_expectation);
        assert_eq!(source_text, source_expectation);
    }
}
