mod error;

pub use error::ParserError;

use crate::TestBoundaries;
use gates_coverage_core_source::Source;
use stack_domain_driven_design_core::port::DrivenPort;

pub trait Parser: DrivenPort {
    fn try_parse_test_boundaries(&self, source: &Source) -> Result<TestBoundaries, ParserError>;
}
