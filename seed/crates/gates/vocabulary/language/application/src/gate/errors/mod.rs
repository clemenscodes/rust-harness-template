use crate::gate::GateError;
use stack_domain_driven_design_core::layer::{ApplicationLayer, Layer};
use std::slice::Iter;
use std::vec::IntoIter;

#[derive(Debug)]
pub struct Errors {
    errors: Vec<GateError>,
}

impl Layer for Errors {
    type Layer = ApplicationLayer;
}

impl FromIterator<GateError> for Errors {
    fn from_iter<ErrorsType: IntoIterator<Item = GateError>>(error_sequence: ErrorsType) -> Self {
        let errors = error_sequence.into_iter().collect();
        Self { errors }
    }
}

impl From<GateError> for Errors {
    fn from(error: GateError) -> Self {
        let errors = vec![error];
        Self { errors }
    }
}

impl IntoIterator for Errors {
    type Item = GateError;
    type IntoIter = IntoIter<GateError>;

    fn into_iter(self) -> Self::IntoIter {
        let Self { errors } = self;
        errors.into_iter()
    }
}

impl<'errors> IntoIterator for &'errors Errors {
    type Item = &'errors GateError;
    type IntoIter = Iter<'errors, GateError>;

    fn into_iter(self) -> Self::IntoIter {
        let Errors { errors } = self;
        errors.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn borrowed_errors_yield_every_error_they_contain() {
        let path_text = "/workspace/crates/ship";
        let path = PathBuf::from(path_text);
        let source_absence = GateError::SourceAbsence { path };
        let error_list = [source_absence];
        let errors: Errors = error_list.into_iter().collect();

        let error_texts: Vec<String> = (&errors).into_iter().map(ToString::to_string).collect();

        let expectation = ["[LANGUAGE] there is no Rust source under `/workspace/crates/ship`."];
        assert_eq!(error_texts, expectation);
    }

    #[test]
    fn a_single_error_turns_into_errors_with_that_error_alone() {
        let path_text = "/workspace/crates/ship";
        let path = PathBuf::from(path_text);
        let source_absence = GateError::SourceAbsence { path };

        let errors = Errors::from(source_absence);

        let error_texts: Vec<String> = errors.into_iter().map(|error| error.to_string()).collect();
        let expectation = ["[LANGUAGE] there is no Rust source under `/workspace/crates/ship`."];
        assert_eq!(error_texts, expectation);
    }
}
