use stack_domain_driven_design_core::layer::{DomainLayer, Layer};
use std::error;
use std::fmt;
use std::io;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ReaderError {
    Source { path: PathBuf, kind: io::ErrorKind },
    Report { path: PathBuf, kind: io::ErrorKind },
}

impl Layer for ReaderError {
    type Layer = DomainLayer;
}

impl fmt::Display for ReaderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Source { path, kind } => {
                let path_text = path.display();
                write!(formatter, "[COVERAGE] cannot read `{path_text}`: {kind}.")
            }
            Self::Report { path, kind } => {
                let path_text = path.display();
                write!(
                    formatter,
                    "[COVERAGE] cannot read the report `{path_text}`: {kind}."
                )
            }
        }
    }
}

impl error::Error for ReaderError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unreadable_source_names_its_path_and_its_error_kind() {
        let path_text = "crates/harbor/src/lib.rs";
        let path = PathBuf::from(path_text);
        let kind = io::ErrorKind::NotFound;
        let error = ReaderError::Source { path, kind };

        let error_text = error.to_string();

        let expectation = "[COVERAGE] cannot read `crates/harbor/src/lib.rs`: entity not found.";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn an_unreadable_report_names_its_path_and_its_error_kind() {
        let path_text = "target/coverage/harbor.json";
        let path = PathBuf::from(path_text);
        let kind = io::ErrorKind::PermissionDenied;
        let error = ReaderError::Report { path, kind };

        let error_text = error.to_string();

        let expectation = "[COVERAGE] cannot read the report `target/coverage/harbor.json`: permission denied.";
        assert_eq!(error_text, expectation);
    }
}
