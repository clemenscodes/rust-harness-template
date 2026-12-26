mod error;

pub use error::ReaderError;

use stack_domain_driven_design_core::port::DrivenPort;
use std::io::Read;
use std::path::{Path, PathBuf};

pub trait Reader: DrivenPort {
    fn try_open_file(&self, path: &Path) -> Result<Box<dyn Read + Send>, ReaderError>;

    fn try_list_sources(&self, path: &Path) -> Result<Vec<PathBuf>, ReaderError>;
}
