mod error;

pub use error::ReaderError;

use crate::Source;
use stack_domain_driven_design_core::port::DrivenPort;
use std::io::Read;
use std::path::Path;

pub trait Reader: DrivenPort {
    fn try_read_source(&self, path: &Path) -> Result<Source, ReaderError>;

    fn try_open_report(&self, path: &Path) -> Result<impl Read + use<Self>, ReaderError>;
}
