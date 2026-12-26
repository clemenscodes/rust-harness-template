use stack_domain_driven_design_core::layer::{DomainLayer, Layer};
use std::error;
use std::ffi::OsString;
use std::fmt;
use std::io;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum SpawnerError {
    ProgramStart {
        program: OsString,
        kind: io::ErrorKind,
    },
}

impl Layer for SpawnerError {
    type Layer = DomainLayer;
}

impl fmt::Display for SpawnerError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ProgramStart { program, kind } => {
                let program_text = program.display();
                write!(
                    formatter,
                    "[COVERAGE] cannot start `{program_text}`: {kind}."
                )
            }
        }
    }
}

impl error::Error for SpawnerError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_program_that_cannot_start_names_the_program_and_its_error_kind() {
        let program = OsString::from("cargo");
        let kind = io::ErrorKind::NotFound;
        let error = SpawnerError::ProgramStart { program, kind };

        let error_text = error.to_string();

        let expectation = "[COVERAGE] cannot start `cargo`: entity not found.";
        assert_eq!(error_text, expectation);
    }
}
