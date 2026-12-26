mod error;

pub use error::ParserError;

use crate::source::{Source, SourceText};
use stack_domain_driven_design_core::port::DrivenPort;

pub trait Parser: DrivenPort {
    fn try_parse_source(&self, source_text: &SourceText) -> Result<Source, ParserError>;
}
