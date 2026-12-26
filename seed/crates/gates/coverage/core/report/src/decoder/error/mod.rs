use crate::decoder::Category;
use gates_coverage_core_span::position;
use stack_domain_driven_design_core::layer::{DomainLayer, Layer};
use std::error;
use std::fmt;
use std::io;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum DecoderError {
    Input {
        kind: io::ErrorKind,
    },
    Export {
        category: Category,
        line: usize,
        column: usize,
        foreign_message: String,
    },
    Message {
        category: Category,
        line: usize,
        column: usize,
        foreign_message: String,
    },
    TestExecutableAbsence,
    File {
        file_index: usize,
        file_count: usize,
    },
    Position {
        path: PathBuf,
        error: position::PositionError,
    },
    Span {
        error: gates_coverage_core_span::SpanError,
    },
}

impl Layer for DecoderError {
    type Layer = DomainLayer;
}

impl fmt::Display for DecoderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Input { kind } => write!(formatter, "[COVERAGE] cannot read the input: {kind}."),
            Self::Export {
                category,
                line,
                column,
                foreign_message,
            } => {
                Self::try_write_export_error(formatter, *category, *line, *column, foreign_message)
            }
            Self::Message {
                category,
                line,
                column,
                foreign_message,
            } => {
                Self::try_write_message_error(formatter, *category, *line, *column, foreign_message)
            }
            Self::TestExecutableAbsence => Self::try_write_test_executable_absence(formatter),
            Self::File {
                file_index,
                file_count,
            } => Self::try_write_file_error(formatter, *file_index, *file_count),
            Self::Position { path, error } => {
                Self::try_write_position_error(formatter, path, error)
            }
            Self::Span { error } => write!(formatter, "{error}"),
        }
    }
}

impl DecoderError {
    fn try_write_export_error(
        formatter: &mut fmt::Formatter<'_>,
        category: Category,
        line: usize,
        column: usize,
        foreign_message: &str,
    ) -> fmt::Result {
        write!(
            formatter,
            "[COVERAGE] the report is not an llvm-cov export: {category} goes wrong at line {line}, column {column}: {foreign_message}."
        )
    }

    fn try_write_message_error(
        formatter: &mut fmt::Formatter<'_>,
        category: Category,
        line: usize,
        column: usize,
        foreign_message: &str,
    ) -> fmt::Result {
        write!(
            formatter,
            "[COVERAGE] a line of the output of the build is no message of Cargo: {category} goes wrong at line {line}, column {column}: {foreign_message}."
        )
    }

    fn try_write_test_executable_absence(formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "[COVERAGE] the build made no executable of a test, so no test can be measured."
        )
    }

    fn try_write_file_error(
        formatter: &mut fmt::Formatter<'_>,
        file_index: usize,
        file_count: usize,
    ) -> fmt::Result {
        write!(
            formatter,
            "[COVERAGE] a region refers to file index {file_index}, but the file indexes of its function end before {file_count}."
        )
    }

    fn try_write_position_error(
        formatter: &mut fmt::Formatter<'_>,
        path: &Path,
        error: &position::PositionError,
    ) -> fmt::Result {
        let path_text = path.display();
        write!(formatter, "[COVERAGE] {path_text}:{error}.")
    }
}

impl error::Error for DecoderError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unreadable_input_names_its_error_kind() {
        let kind = io::ErrorKind::InvalidData;
        let error = DecoderError::Input { kind };

        let error_text = error.to_string();

        let expectation = "[COVERAGE] cannot read the input: invalid data.";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_report_that_is_no_export_names_the_line_and_the_column() {
        let line: usize = 1;
        let column: usize = 7;
        let category = Category::Syntax;
        let foreign_message = String::from("expected value");
        let error = DecoderError::Export {
            category,
            line,
            column,
            foreign_message,
        };

        let error_text = error.to_string();

        let expectation = "[COVERAGE] the report is not an llvm-cov export: its syntax goes wrong at line 1, column 7: expected value.";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_line_that_is_no_message_names_the_line_and_the_column() {
        let line: usize = 1;
        let column: usize = 2;
        let category = Category::Data;
        let foreign_message = String::from("invalid type");
        let error = DecoderError::Message {
            category,
            line,
            column,
            foreign_message,
        };

        let error_text = error.to_string();

        let expectation = "[COVERAGE] a line of the output of the build is no message of Cargo: its data goes wrong at line 1, column 2: invalid type.";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_build_without_a_test_executable_states_the_test_executable_absence() {
        let error = DecoderError::TestExecutableAbsence;

        let error_text = error.to_string();

        let expectation = "[COVERAGE] the build made no executable of a test, so no test can be measured.";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_region_that_refers_to_a_file_index_its_function_lacks_names_the_file_index_and_the_file_count()
     {
        let file_index: usize = 3;
        let file_count: usize = 1;
        let error = DecoderError::File {
            file_index,
            file_count,
        };

        let error_text = error.to_string();

        let expectation = "[COVERAGE] a region refers to file index 3, but the file indexes of its function end before 1.";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_region_with_an_invalid_position_names_its_path_and_states_the_position_error() {
        let path_text = "crates/harbor/src/lib.rs";
        let path = PathBuf::from(path_text);
        let line: usize = 0;
        let column: usize = 9;
        let position_error = position::PositionError::Position { line, column };
        let error = DecoderError::Position {
            path,
            error: position_error,
        };

        let error_text = error.to_string();

        let expectation = "[COVERAGE] crates/harbor/src/lib.rs:0:9 is not a valid position: lines and columns start at 1.";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_region_that_is_no_span_states_the_span_error() {
        let path_text = "crates/harbor/src/lib.rs";
        let path = PathBuf::from(path_text);
        let start_line: usize = 4;
        let start_column: usize = 1;
        let end_line: usize = 3;
        let end_column: usize = 9;
        let start_position = position::Position::try_from((start_line, start_column)).unwrap();
        let end_position = position::Position::try_from((end_line, end_column)).unwrap();
        let span_error = gates_coverage_core_span::SpanError::Order {
            path,
            start_position,
            end_position,
        };
        let error = DecoderError::Span { error: span_error };

        let error_text = error.to_string();

        let expectation = "[COVERAGE] crates/harbor/src/lib.rs:4:1: the span ends at 3:9, before it starts.";
        assert_eq!(error_text, expectation);
    }
}
