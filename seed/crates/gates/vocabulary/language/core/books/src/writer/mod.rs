mod directory_presence;
mod error;

pub use directory_presence::DirectoryPresence;
pub use error::WriterError;

use stack_domain_driven_design_core::port::DrivenPort;
use std::io::Write;
use std::path::Path;

pub trait Writer: DrivenPort {
    fn try_create_file(&self, path: &Path) -> Result<Box<dyn Write + Send>, WriterError>;

    fn try_replace_file(&self, path: &Path) -> Result<(), WriterError>;

    fn try_detect_directory(&self, directory: &Path) -> Result<DirectoryPresence, WriterError>;
}
