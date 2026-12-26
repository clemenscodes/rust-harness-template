use stack_domain_driven_design_core::layer::{DomainLayer, Layer};
use std::error;
use std::fmt;
use std::io;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum ProfileStoreError {
    ProfileDirectory { path: PathBuf, kind: io::ErrorKind },
    ReportFile { path: PathBuf, kind: io::ErrorKind },
}

impl Layer for ProfileStoreError {
    type Layer = DomainLayer;
}

impl fmt::Display for ProfileStoreError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ProfileDirectory { path, kind } => {
                let path_text = path.display();
                write!(
                    formatter,
                    "[COVERAGE] cannot store the profiles of the measurement in the directory `{path_text}`: {kind}."
                )
            }
            Self::ReportFile { path, kind } => {
                let path_text = path.display();
                write!(
                    formatter,
                    "[COVERAGE] cannot write the report `{path_text}`: {kind}."
                )
            }
        }
    }
}

impl error::Error for ProfileStoreError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_profile_directory_that_cannot_be_used_names_its_path_and_its_error_kind() {
        let path_text = "target/coverage/profiles/7";
        let path = PathBuf::from(path_text);
        let kind = io::ErrorKind::PermissionDenied;
        let error = ProfileStoreError::ProfileDirectory { path, kind };

        let error_text = error.to_string();

        let expectation = "[COVERAGE] cannot store the profiles of the measurement in the directory `target/coverage/profiles/7`: permission denied.";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_report_file_that_the_profile_store_refuses_names_its_path_and_its_error_kind() {
        let path_text = "target/coverage/harbor.json";
        let path = PathBuf::from(path_text);
        let kind = io::ErrorKind::PermissionDenied;
        let error = ProfileStoreError::ReportFile { path, kind };

        let error_text = error.to_string();

        let expectation = "[COVERAGE] cannot write the report `target/coverage/harbor.json`: permission denied.";
        assert_eq!(error_text, expectation);
    }
}
