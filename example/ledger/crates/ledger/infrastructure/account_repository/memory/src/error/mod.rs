use domain_driven_design_application::layer::{InfrastructureLayer, Layer};
use std::error;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ActorAbsence;

impl Layer for ActorAbsence {
    type Layer = InfrastructureLayer;
}

impl fmt::Display for ActorAbsence {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "the actor that stores the accounts has ended")
    }
}

impl error::Error for ActorAbsence {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_absence_of_the_actor_reads_as_its_end() {
        let text = ActorAbsence.to_string();

        assert_eq!(text, "the actor that stores the accounts has ended");
    }
}
