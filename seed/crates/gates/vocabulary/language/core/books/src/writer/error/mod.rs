use stack_domain_driven_design_core::layer::{DomainLayer, Layer};
use std::error;
use std::fmt;
use std::io;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum WriterError {
    File {
        path: PathBuf,
        kind: io::ErrorKind,
    },
    Replacement {
        path: PathBuf,
        kind: io::ErrorKind,
    },
    Removal {
        path: PathBuf,
        replacement_kind: io::ErrorKind,
        temporary_path: PathBuf,
        kind: io::ErrorKind,
    },
    Directory {
        path: PathBuf,
        kind: io::ErrorKind,
    },
}

impl Layer for WriterError {
    type Layer = DomainLayer;
}

impl fmt::Display for WriterError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::File { path, kind } | Self::Replacement { path, kind } => {
                let path_text = path.display();
                write!(formatter, "[LANGUAGE] cannot write `{path_text}`: {kind}.")
            }
            Self::Removal {
                path,
                replacement_kind,
                temporary_path,
                kind,
            } => {
                let path_text = path.display();
                let temporary_path_text = temporary_path.display();
                write!(
                    formatter,
                    "[LANGUAGE] cannot write `{path_text}`: {replacement_kind}, and the temporary file `{temporary_path_text}` remains because it cannot be removed: {kind}."
                )
            }
            Self::Directory { path, kind } => {
                let path_text = path.display();
                write!(
                    formatter,
                    "[LANGUAGE] cannot check whether `{path_text}` is a directory: {kind}."
                )
            }
        }
    }
}

impl error::Error for WriterError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_that_cannot_be_created_names_its_path_and_its_error_kind() {
        let path = PathBuf::from("crates/harbor/docs/UBIQUITOUS_LANGUAGE.md");
        let kind = io::ErrorKind::PermissionDenied;
        let error = WriterError::File { path, kind };

        let error_text = error.to_string();

        let expectation = "[LANGUAGE] cannot write `crates/harbor/docs/UBIQUITOUS_LANGUAGE.md`: permission denied.";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_file_that_cannot_be_replaced_names_its_path_and_its_error_kind() {
        let path = PathBuf::from("crates/harbor/docs/UBIQUITOUS_LANGUAGE.md");
        let kind = io::ErrorKind::PermissionDenied;
        let error = WriterError::Replacement { path, kind };

        let error_text = error.to_string();

        let expectation = "[LANGUAGE] cannot write `crates/harbor/docs/UBIQUITOUS_LANGUAGE.md`: permission denied.";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_temporary_file_that_cannot_be_removed_names_both_paths_and_both_kinds() {
        let path = PathBuf::from("crates/harbor/docs/UBIQUITOUS_LANGUAGE.md");
        let replacement_kind = io::ErrorKind::PermissionDenied;
        let temporary_path = PathBuf::from("crates/harbor/docs/UBIQUITOUS_LANGUAGE.md.7");
        let kind = io::ErrorKind::NotFound;
        let error = WriterError::Removal {
            path,
            replacement_kind,
            temporary_path,
            kind,
        };

        let error_text = error.to_string();

        let expectation = "[LANGUAGE] cannot write `crates/harbor/docs/UBIQUITOUS_LANGUAGE.md`: permission denied, and the temporary file `crates/harbor/docs/UBIQUITOUS_LANGUAGE.md.7` remains because it cannot be removed: entity not found.";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_directory_that_cannot_be_checked_names_its_path_and_its_error_kind() {
        let path = PathBuf::from("crates/harbor/docs");
        let kind = io::ErrorKind::PermissionDenied;
        let error = WriterError::Directory { path, kind };

        let error_text = error.to_string();

        let expectation = "[LANGUAGE] cannot check whether `crates/harbor/docs` is a directory: permission denied.";
        assert_eq!(error_text, expectation);
    }
}
