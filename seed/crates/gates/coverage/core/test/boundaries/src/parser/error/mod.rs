use crate::test_boundary;
use stack_domain_driven_design_core::layer::{DomainLayer, Layer};
use std::error;
use std::fmt;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ParserError {
    Syntax {
        path: PathBuf,
        line: usize,
        column: usize,
        foreign_message: String,
    },
    TestBoundary {
        error: test_boundary::TestBoundaryError,
    },
}

impl Layer for ParserError {
    type Layer = DomainLayer;
}

impl fmt::Display for ParserError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Syntax {
                path,
                line,
                column,
                foreign_message,
            } => {
                let path_text = path.display();
                write!(
                    formatter,
                    "[COVERAGE] {path_text}:{line}:{column}: the source is not valid Rust: {foreign_message}."
                )
            }
            Self::TestBoundary { error } => write!(formatter, "{error}"),
        }
    }
}

impl error::Error for ParserError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_source_that_is_no_rust_names_its_path_its_line_its_column_and_the_syn_message() {
        let path_text = "crates/harbor/src/lib.rs";
        let path = PathBuf::from(path_text);
        let line: usize = 3;
        let column: usize = 5;
        let foreign_message = String::from("expected `;`");
        let error = ParserError::Syntax {
            path,
            line,
            column,
            foreign_message,
        };

        let error_text = error.to_string();

        let expectation = "[COVERAGE] crates/harbor/src/lib.rs:3:5: the source is not valid Rust: expected `;`.";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_test_module_whose_opening_line_is_past_its_closing_line_states_the_test_boundary_error() {
        let path_text = "crates/harbor/src/lib.rs";
        let path = PathBuf::from(path_text);
        let opening_line: usize = 9;
        let closing_line: usize = 7;
        let test_boundary_error = test_boundary::TestBoundaryError::Line {
            path,
            opening_line,
            closing_line,
        };
        let error = ParserError::TestBoundary {
            error: test_boundary_error,
        };

        let error_text = error.to_string();

        let expectation = "[COVERAGE] a test module in `crates/harbor/src/lib.rs` opens on line 9 and closes on line 7, but its opening line must be at least 1 and at most its closing line.";
        assert_eq!(error_text, expectation);
    }
}
