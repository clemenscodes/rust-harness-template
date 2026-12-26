use gates_coverage_core_report::decoder;
use gates_coverage_core_span::position;
use stack_domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use std::io;
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum JavaScriptObjectNotationError {
    Input {
        error: io::Error,
    },
    Export {
        error: serde_json::Error,
    },
    Message {
        error: serde_json::Error,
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

impl Layer for JavaScriptObjectNotationError {
    type Layer = InfrastructureLayer;
}

impl From<io::Error> for JavaScriptObjectNotationError {
    fn from(error: io::Error) -> Self {
        Self::Input { error }
    }
}

impl From<serde_json::Error> for JavaScriptObjectNotationError {
    fn from(error: serde_json::Error) -> Self {
        Self::Export { error }
    }
}

impl From<(&Path, position::PositionError)> for JavaScriptObjectNotationError {
    fn from((region_path, error): (&Path, position::PositionError)) -> Self {
        let path = region_path.to_path_buf();
        Self::Position { path, error }
    }
}

impl From<gates_coverage_core_span::SpanError> for JavaScriptObjectNotationError {
    fn from(error: gates_coverage_core_span::SpanError) -> Self {
        Self::Span { error }
    }
}

impl From<JavaScriptObjectNotationError> for decoder::DecoderError {
    fn from(error: JavaScriptObjectNotationError) -> Self {
        match error {
            JavaScriptObjectNotationError::Input { error } => {
                let kind = error.kind();
                Self::Input { kind }
            }
            JavaScriptObjectNotationError::Export { error } => {
                let category = compose_category(&error);
                let line = error.line();
                let column = error.column();
                Self::Export {
                    category,
                    line,
                    column,
                    foreign_message: error.to_string(),
                }
            }
            JavaScriptObjectNotationError::Message { error } => {
                let category = compose_category(&error);
                let line = error.line();
                let column = error.column();
                Self::Message {
                    category,
                    line,
                    column,
                    foreign_message: error.to_string(),
                }
            }
            JavaScriptObjectNotationError::TestExecutableAbsence => Self::TestExecutableAbsence,
            JavaScriptObjectNotationError::File {
                file_index,
                file_count,
            } => Self::File {
                file_index,
                file_count,
            },
            JavaScriptObjectNotationError::Position { path, error } => {
                Self::Position { path, error }
            }
            JavaScriptObjectNotationError::Span { error } => Self::Span { error },
        }
    }
}

fn compose_category(error: &serde_json::Error) -> decoder::Category {
    match error.classify() {
        serde_json::error::Category::Io => decoder::Category::Input,
        serde_json::error::Category::Syntax => decoder::Category::Syntax,
        serde_json::error::Category::Data => decoder::Category::Data,
        serde_json::error::Category::Eof => decoder::Category::End,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unreadable_input_is_a_decoder_error_with_the_input_error_kind() {
        let kind = io::ErrorKind::InvalidData;
        let input_error = io::Error::from(kind);
        let error = JavaScriptObjectNotationError::from(input_error);

        let decoder_error = decoder::DecoderError::from(error);

        let expectation = decoder::DecoderError::Input { kind };
        assert_eq!(decoder_error, expectation);
    }

    #[test]
    fn a_report_that_is_no_export_is_a_decoder_error_with_the_serde_json_line_and_column() {
        let text = "export";
        let syntax_error = serde_json::from_str::<usize>(text).unwrap_err();
        let error = JavaScriptObjectNotationError::from(syntax_error);

        let decoder_error = decoder::DecoderError::from(error);

        let line: usize = 1;
        let column: usize = 1;
        let category = decoder::Category::Syntax;
        let foreign_message = String::from("expected value at line 1 column 1");
        let expectation = decoder::DecoderError::Export {
            category,
            line,
            column,
            foreign_message,
        };
        assert_eq!(decoder_error, expectation);
    }

    #[test]
    fn a_line_that_is_no_message_is_a_decoder_error_with_the_serde_json_line_and_column() {
        let text = "\n  message";
        let syntax_error = serde_json::from_str::<usize>(text).unwrap_err();
        let error = JavaScriptObjectNotationError::Message {
            error: syntax_error,
        };

        let decoder_error = decoder::DecoderError::from(error);

        let line: usize = 2;
        let column: usize = 3;
        let category = decoder::Category::Syntax;
        let foreign_message = String::from("expected value at line 2 column 3");
        let expectation = decoder::DecoderError::Message {
            category,
            line,
            column,
            foreign_message,
        };
        assert_eq!(decoder_error, expectation);
    }

    #[test]
    fn a_build_without_a_test_executable_is_the_decoder_error_for_the_test_executable_absence() {
        let error = JavaScriptObjectNotationError::TestExecutableAbsence;

        let decoder_error = decoder::DecoderError::from(error);

        let expectation = decoder::DecoderError::TestExecutableAbsence;
        assert_eq!(decoder_error, expectation);
    }

    #[test]
    fn a_region_that_refers_to_a_file_index_its_function_lacks_is_a_decoder_error_with_the_file_index_and_the_file_count()
     {
        let file_index: usize = 3;
        let file_count: usize = 1;
        let error = JavaScriptObjectNotationError::File {
            file_index,
            file_count,
        };

        let decoder_error = decoder::DecoderError::from(error);

        let expectation = decoder::DecoderError::File {
            file_index,
            file_count,
        };
        assert_eq!(decoder_error, expectation);
    }

    #[test]
    fn a_region_with_an_invalid_position_is_a_decoder_error_with_its_path_and_the_position_error() {
        let path_text = "crates/harbor/src/lib.rs";
        let path = Path::new(path_text);
        let line: usize = 0;
        let column: usize = 9;
        let position_error = position::PositionError::Position { line, column };
        let error = JavaScriptObjectNotationError::from((path, position_error));

        let decoder_error = decoder::DecoderError::from(error);

        let region_path = path.to_path_buf();
        let expectation = decoder::DecoderError::Position {
            path: region_path,
            error: position_error,
        };
        assert_eq!(decoder_error, expectation);
    }

    #[test]
    fn a_region_that_is_no_span_is_a_decoder_error_with_the_span_error() {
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
        let error = JavaScriptObjectNotationError::from(span_error.clone());

        let decoder_error = decoder::DecoderError::from(error);

        let expectation = decoder::DecoderError::Span { error: span_error };
        assert_eq!(decoder_error, expectation);
    }

    #[test]
    fn every_serde_json_category_is_a_decoder_category() {
        let syntax_error = serde_json::from_str::<usize>("export").unwrap_err();
        let end_error = serde_json::from_str::<usize>("\"export").unwrap_err();
        let data_error = serde_json::from_str::<usize>("true").unwrap_err();
        let kind = io::ErrorKind::InvalidData;
        let input_error = serde_json::Error::io(io::Error::from(kind));

        let syntax = compose_category(&syntax_error);
        let end_category = compose_category(&end_error);
        let data = compose_category(&data_error);
        let input = compose_category(&input_error);

        assert_eq!(syntax, decoder::Category::Syntax);
        assert_eq!(end_category, decoder::Category::End);
        assert_eq!(data, decoder::Category::Data);
        assert_eq!(input, decoder::Category::Input);
    }
}
