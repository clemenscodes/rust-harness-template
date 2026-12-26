use stack_domain_driven_design_core::layer::{DomainLayer, Layer};
use std::error;
use std::fmt;
use std::io;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ReaderError {
    File { path: PathBuf, kind: io::ErrorKind },
    Directory { path: PathBuf, kind: io::ErrorKind },
}

impl Layer for ReaderError {
    type Layer = DomainLayer;
}

impl fmt::Display for ReaderError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File { path, kind } => {
                let path_text = path.display();
                write!(formatter, "[LANGUAGE] cannot read `{path_text}`: {kind}.")
            }
            Self::Directory { path, kind } => {
                let path_text = path.display();
                write!(
                    formatter,
                    "[LANGUAGE] cannot list the sources in `{path_text}`: {kind}."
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
    fn a_file_that_cannot_be_read_names_its_path_and_its_error_kind() {
        let path = PathBuf::from("crates/harbor/src/lib.rs");
        let kind = io::ErrorKind::PermissionDenied;
        let error = ReaderError::File { path, kind };

        let error_text = error.to_string();

        let expectation = "[LANGUAGE] cannot read `crates/harbor/src/lib.rs`: permission denied.";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_directory_that_cannot_be_listed_names_its_path_and_its_error_kind() {
        let path = PathBuf::from("crates/harbor/src");
        let kind = io::ErrorKind::PermissionDenied;
        let error = ReaderError::Directory { path, kind };

        let error_text = error.to_string();

        let expectation = "[LANGUAGE] cannot list the sources in `crates/harbor/src`: permission denied.";
        assert_eq!(error_text, expectation);
    }
}
