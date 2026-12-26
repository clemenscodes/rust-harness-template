use gates_vocabulary_language_core_language::parser;
use proc_macro2::LineColumn;
use stack_domain_driven_design_core::layer::{InfrastructureLayer, Layer};

#[derive(Clone, Debug)]
pub enum SyntaxError {
    Syntax {
        line: usize,
        column: usize,
        error: ::syn::Error,
    },
}

impl Layer for SyntaxError {
    type Layer = InfrastructureLayer;
}

impl From<::syn::Error> for SyntaxError {
    fn from(error: ::syn::Error) -> Self {
        let span = error.span();
        let LineColumn {
            line,
            column: column_offset,
        } = span.start();
        let column = column_offset + 1;
        Self::Syntax {
            line,
            column,
            error,
        }
    }
}

impl From<proc_macro2::LexError> for SyntaxError {
    fn from(token_error: proc_macro2::LexError) -> Self {
        let error = ::syn::Error::from(token_error);
        Self::from(error)
    }
}

impl From<SyntaxError> for parser::ParserError {
    fn from(error: SyntaxError) -> Self {
        match error {
            SyntaxError::Syntax {
                line,
                column,
                error,
            } => Self::Syntax {
                line,
                column,
                foreign_message: error.to_string(),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_syntax_error_is_a_parser_error_with_its_line_its_column_and_the_syn_message() {
        let span = proc_macro2::Span::call_site();
        let syntax_error = ::syn::Error::new(span, "expected item");
        let error = SyntaxError::from(syntax_error);

        let parser_error = parser::ParserError::from(error);

        let line: usize = 1;
        let column: usize = 1;
        let foreign_message = String::from("expected item");
        let expectation = parser::ParserError::Syntax {
            line,
            column,
            foreign_message,
        };
        assert_eq!(parser_error, expectation);
    }
}
