use gates_coverage_core_report::decoder;
use gates_coverage_core_source::reader;
use gates_coverage_core_test_boundaries::parser;
use stack_domain_driven_design_core::layer::{ApplicationLayer, Layer};
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum GateError {
    Reader { error: reader::ReaderError },
    Decoder { error: decoder::DecoderError },
    Parser { error: parser::ParserError },
}

impl Layer for GateError {
    type Layer = ApplicationLayer;
}

impl From<reader::ReaderError> for GateError {
    fn from(error: reader::ReaderError) -> Self {
        Self::Reader { error }
    }
}

impl From<decoder::DecoderError> for GateError {
    fn from(error: decoder::DecoderError) -> Self {
        Self::Decoder { error }
    }
}

impl From<parser::ParserError> for GateError {
    fn from(error: parser::ParserError) -> Self {
        Self::Parser { error }
    }
}

impl fmt::Display for GateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Reader { error } => write!(formatter, "{error}"),
            Self::Decoder { error } => write!(formatter, "{error}"),
            Self::Parser { error } => write!(formatter, "{error}"),
        }
    }
}

impl error::Error for GateError {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;
    use std::path::PathBuf;

    #[test]
    fn a_reader_error_reads_as_the_reader_states_it() {
        let path_text = "crates/harbor/src/lib.rs";
        let path = PathBuf::from(path_text);
        let kind = io::ErrorKind::NotFound;
        let reader_error = reader::ReaderError::Source { path, kind };
        let error = GateError::from(reader_error);

        let error_text = error.to_string();

        let expectation = "[COVERAGE] cannot read `crates/harbor/src/lib.rs`: entity not found.";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_decoder_error_reads_as_the_decoder_states_it() {
        let kind = io::ErrorKind::InvalidData;
        let decoder_error = decoder::DecoderError::Input { kind };
        let error = GateError::from(decoder_error);

        let error_text = error.to_string();

        let expectation = "[COVERAGE] cannot read the input: invalid data.";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_parser_error_reads_as_the_parser_states_it() {
        let path_text = "crates/harbor/src/lib.rs";
        let path = PathBuf::from(path_text);
        let line: usize = 2;
        let column: usize = 4;
        let foreign_message = String::from("expected `;`");
        let parser_error = parser::ParserError::Syntax {
            path,
            line,
            column,
            foreign_message,
        };
        let error = GateError::from(parser_error);

        let error_text = error.to_string();

        let expectation = "[COVERAGE] crates/harbor/src/lib.rs:2:4: the source is not valid Rust: expected `;`.";
        assert_eq!(error_text, expectation);
    }
}
