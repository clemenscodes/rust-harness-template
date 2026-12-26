use gates_coverage_core_test_boundaries::{parser, test_boundary};
use proc_macro2::LineColumn;
use stack_domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use std::path::{Path, PathBuf};

#[derive(Clone, Debug)]
pub enum SyntaxError {
    Syntax {
        path: PathBuf,
        line: usize,
        column: usize,
        error: ::syn::Error,
    },
    TestBoundary {
        error: test_boundary::TestBoundaryError,
    },
}

impl Layer for SyntaxError {
    type Layer = InfrastructureLayer;
}

impl From<(&Path, ::syn::Error)> for SyntaxError {
    fn from((source_path, error): (&Path, ::syn::Error)) -> Self {
        let path = source_path.to_path_buf();
        let LineColumn {
            line,
            column: column_offset,
        } = error.span().start();
        let column = column_offset + 1;
        Self::Syntax {
            path,
            line,
            column,
            error,
        }
    }
}

impl From<test_boundary::TestBoundaryError> for SyntaxError {
    fn from(error: test_boundary::TestBoundaryError) -> Self {
        Self::TestBoundary { error }
    }
}

impl From<SyntaxError> for parser::ParserError {
    fn from(error: SyntaxError) -> Self {
        match error {
            SyntaxError::Syntax {
                path,
                line,
                column,
                error,
            } => Self::Syntax {
                path,
                line,
                column,
                foreign_message: error.to_string(),
            },
            SyntaxError::TestBoundary { error } => Self::TestBoundary { error },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_source_that_is_no_rust_is_a_parser_error_with_its_path_its_line_its_column_and_the_syn_message()
     {
        let path_text = "crates/harbor/src/lib.rs";
        let path = Path::new(path_text);
        let span = proc_macro2::Span::call_site();
        let syntax_error = ::syn::Error::new(span, "expected item");
        let error = SyntaxError::from((path, syntax_error));

        let parser_error = parser::ParserError::from(error);

        let source_path = path.to_path_buf();
        let line: usize = 1;
        let column: usize = 1;
        let foreign_message = String::from("expected item");
        let expectation = parser::ParserError::Syntax {
            path: source_path,
            line,
            column,
            foreign_message,
        };
        assert_eq!(parser_error, expectation);
    }

    #[test]
    fn a_test_module_that_is_no_line_range_is_a_parser_error_with_its_test_boundary_error() {
        let path_text = "crates/harbor/src/lib.rs";
        let path = PathBuf::from(path_text);
        let opening_line: usize = 5;
        let closing_line: usize = 3;
        let line_error = test_boundary::TestBoundaryError::Line {
            path,
            opening_line,
            closing_line,
        };
        let error = SyntaxError::from(line_error.clone());

        let parser_error = parser::ParserError::from(error);

        let expectation = parser::ParserError::TestBoundary { error: line_error };
        assert_eq!(parser_error, expectation);
    }
}
