use crate::measurement::MeasurementError;
use stack_domain_driven_design_core::layer::{ApplicationLayer, Layer};
use std::process::ExitCode;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum Outcome {
    Success,
    Error,
}

impl Layer for Outcome {
    type Layer = ApplicationLayer;
}

impl From<&Result<(), MeasurementError>> for Outcome {
    fn from(measurement: &Result<(), MeasurementError>) -> Self {
        match measurement {
            Ok(()) => Self::Success,
            Err(_) => Self::Error,
        }
    }
}

impl From<Outcome> for ExitCode {
    fn from(outcome: Outcome) -> Self {
        match outcome {
            Outcome::Success => Self::SUCCESS,
            Outcome::Error => Self::FAILURE,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_success_leaves_the_success_status() {
        let outcome = Outcome::Success;

        let exit_code = ExitCode::from(outcome);

        let expectation = ExitCode::SUCCESS;
        assert_eq!(exit_code, expectation);
    }

    #[test]
    fn an_error_leaves_the_failure_status() {
        let outcome = Outcome::Error;

        let exit_code = ExitCode::from(outcome);

        let expectation = ExitCode::FAILURE;
        assert_eq!(exit_code, expectation);
    }

    #[test]
    fn a_measurement_that_writes_its_report_is_a_success_and_a_failing_measurement_is_an_error() {
        let success_measurement = Ok(());
        let error_measurement = Err(MeasurementError::Words);

        let success_outcome = Outcome::from(&success_measurement);
        let error_outcome = Outcome::from(&error_measurement);

        assert_eq!(success_outcome, Outcome::Success);
        assert_eq!(error_outcome, Outcome::Error);
    }
}
