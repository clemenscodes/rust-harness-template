use stack_domain_driven_design_core::layer::{DomainLayer, Layer};
use std::error;
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ParserError {
    Syntax {
        line: usize,
        column: usize,
        foreign_message: String,
    },
}

impl Layer for ParserError {
    type Layer = DomainLayer;
}

impl fmt::Display for ParserError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax {
                line,
                column,
                foreign_message,
            } => {
                write!(
                    formatter,
                    "{line}:{column}: the source is not valid Rust: {foreign_message}"
                )
            }
        }
    }
}

impl error::Error for ParserError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_source_that_is_no_rust_names_the_line_the_column_and_the_parser_message() {
        let line: usize = 3;
        let column: usize = 7;
        let foreign_message = String::from("expected `;`");
        let error = ParserError::Syntax {
            line,
            column,
            foreign_message,
        };

        let error_text = error.to_string();

        let expectation = "3:7: the source is not valid Rust: expected `;`";
        assert_eq!(error_text, expectation);
    }
}
