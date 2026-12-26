use gates_coverage_core_invocation::spawner;
use gates_coverage_core_profile_directory::profile_store;
use gates_coverage_core_report::decoder;
use stack_domain_driven_design_core::layer::{ApplicationLayer, Layer};
use std::error;
use std::ffi::{OsStr, OsString};
use std::fmt;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum MeasurementError {
    Words,
    Invocation {
        error: gates_coverage_core_invocation::InvocationError,
    },
    Spawner {
        error: spawner::SpawnerError,
    },
    Failure {
        program: OsString,
        status: String,
    },
    Decoder {
        error: decoder::DecoderError,
    },
    ProfileTools {
        error: gates_coverage_core_profile_tools::ProfileToolsError,
    },
    ProfileAbsence,
    ProfileStore {
        error: profile_store::ProfileStoreError,
    },
}

impl Layer for MeasurementError {
    type Layer = ApplicationLayer;
}

impl From<gates_coverage_core_invocation::InvocationError> for MeasurementError {
    fn from(error: gates_coverage_core_invocation::InvocationError) -> Self {
        Self::Invocation { error }
    }
}

impl From<spawner::SpawnerError> for MeasurementError {
    fn from(error: spawner::SpawnerError) -> Self {
        Self::Spawner { error }
    }
}

impl From<decoder::DecoderError> for MeasurementError {
    fn from(error: decoder::DecoderError) -> Self {
        Self::Decoder { error }
    }
}

impl From<gates_coverage_core_profile_tools::ProfileToolsError> for MeasurementError {
    fn from(error: gates_coverage_core_profile_tools::ProfileToolsError) -> Self {
        Self::ProfileTools { error }
    }
}

impl From<profile_store::ProfileStoreError> for MeasurementError {
    fn from(error: profile_store::ProfileStoreError) -> Self {
        Self::ProfileStore { error }
    }
}

impl fmt::Display for MeasurementError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Words => Self::try_write_words_error(formatter),
            Self::Invocation { error } => write!(formatter, "{error}"),
            Self::Spawner { error } => write!(formatter, "{error}"),
            Self::Failure { program, status } => {
                Self::try_write_failure(formatter, program, status)
            }
            Self::Decoder { error } => write!(formatter, "{error}"),
            Self::ProfileTools { error } => write!(formatter, "{error}"),
            Self::ProfileAbsence => Self::try_write_profile_absence(formatter),
            Self::ProfileStore { error } => write!(formatter, "{error}"),
        }
    }
}

impl MeasurementError {
    fn try_write_words_error(formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "[COVERAGE] a measurement takes the path of its report, the command of the build, `--` and the command of the tests."
        )
    }

    fn try_write_failure(
        formatter: &mut fmt::Formatter<'_>,
        program: &OsStr,
        status: &str,
    ) -> fmt::Result {
        let program_text = program.display();
        write!(
            formatter,
            "[COVERAGE] `{program_text}` ended with {status}."
        )
    }

    fn try_write_profile_absence(formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "[COVERAGE] the tests left no profile, so their build was not instrumented for coverage."
        )
    }
}

impl error::Error for MeasurementError {}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;
    use std::path::PathBuf;

    #[test]
    fn a_words_error_names_what_a_measurement_takes() {
        let error = MeasurementError::Words;

        let error_text = error.to_string();

        let expectation = "[COVERAGE] a measurement takes the path of its report, the command of the build, `--` and the command of the tests.";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn an_invocation_error_is_the_error_from_the_invocation() {
        let invocation_error = gates_coverage_core_invocation::InvocationError::ProgramAbsence;
        let error = MeasurementError::from(invocation_error);

        let error_text = error.to_string();

        let expectation = invocation_error.to_string();
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_spawner_error_reads_as_the_spawner_states_it() {
        let program = OsString::from("cargo");
        let kind = io::ErrorKind::NotFound;
        let spawner_error = spawner::SpawnerError::ProgramStart { program, kind };
        let error = MeasurementError::from(spawner_error);

        let error_text = error.to_string();

        let expectation = "[COVERAGE] cannot start `cargo`: entity not found.";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_failure_names_the_program_and_its_status() {
        let program = OsString::from("cargo");
        let status = String::from("exit status: 101");
        let error = MeasurementError::Failure { program, status };

        let error_text = error.to_string();

        let expectation = "[COVERAGE] `cargo` ended with exit status: 101.";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_decoder_error_reads_as_the_decoder_states_it() {
        let decoder_error = decoder::DecoderError::TestExecutableAbsence;
        let error = MeasurementError::from(decoder_error);

        let error_text = error.to_string();

        let expectation = "[COVERAGE] the build made no executable of a test, so no test can be measured.";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_profile_tools_error_is_the_error_from_the_profile_tools() {
        let profile_tools_error = gates_coverage_core_profile_tools::ProfileToolsError::LibraryDirectoryAbsence;
        let error = MeasurementError::from(profile_tools_error);

        let error_text = error.to_string();

        let expectation = profile_tools_error.to_string();
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_profile_absence_states_that_the_build_was_not_instrumented() {
        let error = MeasurementError::ProfileAbsence;

        let error_text = error.to_string();

        let expectation = "[COVERAGE] the tests left no profile, so their build was not instrumented for coverage.";
        assert_eq!(error_text, expectation);
    }

    #[test]
    fn a_profile_store_error_reads_as_the_profile_store_states_it() {
        let path_text = "target/moon/coverage/harbor.json";
        let path = PathBuf::from(path_text);
        let kind = io::ErrorKind::PermissionDenied;
        let profile_store_error = profile_store::ProfileStoreError::ReportFile { path, kind };
        let error = MeasurementError::from(profile_store_error);

        let error_text = error.to_string();

        let expectation = "[COVERAGE] cannot write the report `target/moon/coverage/harbor.json`: permission denied.";
        assert_eq!(error_text, expectation);
    }
}
