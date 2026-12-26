use gates_vocabulary_language_core_foreign_name::ForeignName;
use gates_vocabulary_language_core_language::vocabulary::word;
use stack_domain_driven_design_core::layer::{DomainLayer, Layer};
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DecoderError {
    Syntax {
        line: usize,
        column: usize,
        foreign_message: String,
    },
    DependencyTable,
    Workspace,
    Path {
        foreign_name: ForeignName,
    },
    PackageTable,
    PackageIdentifier,
    Identifier {
        error: word::WordError,
    },
    Target,
    Entries {
        error: crate::DependenciesError,
    },
}

impl Layer for DecoderError {
    type Layer = DomainLayer;
}

impl fmt::Display for DecoderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax {
                line,
                column,
                foreign_message,
            } => {
                write!(
                    formatter,
                    "the text is no TOML at line {line}, column {column}: {foreign_message}"
                )
            }
            Self::DependencyTable => {
                write!(formatter, "the manifest's dependencies are not a table")
            }
            Self::Workspace => write!(formatter, "the manifest's workspace is not a table"),
            Self::Path { foreign_name } => {
                write!(
                    formatter,
                    "the path of the dependency `{foreign_name}` is not a string"
                )
            }
            Self::PackageTable => write!(formatter, "the manifest's package is not a table"),
            Self::PackageIdentifier => write!(formatter, "the package name is not a string"),
            Self::Identifier { error } => write!(formatter, "{error}"),
            Self::Target => write!(
                formatter,
                "the manifest's targets are not a table of tables"
            ),
            Self::Entries { error } => write!(formatter, "{error}"),
        }
    }
}

impl error::Error for DecoderError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_text_that_is_no_toml_names_the_line_and_the_column() {
        let line: usize = 2;
        let column: usize = 5;
        let foreign_message = String::from("invalid table header");
        let error = DecoderError::Syntax {
            line,
            column,
            foreign_message,
        };

        let error_text = error.to_string();

        let expectation = "the text is no TOML at line 2, column 5: invalid table header";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn every_table_with_the_wrong_type_names_the_table() {
        let errors = [
            DecoderError::DependencyTable,
            DecoderError::Workspace,
            DecoderError::PackageTable,
            DecoderError::PackageIdentifier,
            DecoderError::Target,
        ];

        let error_texts = errors.map(|error| error.to_string());

        let expectation = [
            "the manifest's dependencies are not a table",
            "the manifest's workspace is not a table",
            "the manifest's package is not a table",
            "the package name is not a string",
            "the manifest's targets are not a table of tables",
        ];
        assert_eq!(error_texts, expectation);
    }

    #[test]
    fn a_path_that_is_no_string_names_its_dependency() {
        let foreign_name = ForeignName::from("serde");
        let error = DecoderError::Path { foreign_name };

        let error_text = error.to_string();

        let expectation = "the path of the dependency `serde` is not a string";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_package_name_that_is_no_identifier_states_the_word_error() {
        let text = String::from("9lives");
        let word_error = word::WordError::Word { text };
        let error = DecoderError::Identifier { error: word_error };

        let error_text = error.to_string();

        let expectation = "`9lives` is not a word";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_dependency_listed_twice_states_the_entries_error() {
        let foreign_name = ForeignName::from("serde");
        let entries_error = crate::DependenciesError::Entry { foreign_name };
        let error = DecoderError::Entries {
            error: entries_error,
        };

        let error_text = error.to_string();

        let expectation = "a dependency table lists `serde` twice";
        assert_eq!(error_text, expectation);
    }
}
