mod error;

pub use error::ProfileStoreError;

use crate::ProfileDirectory;
use gates_coverage_core_report::ReportFile;
use stack_domain_driven_design_core::port::DrivenPort;
use std::path::{Path, PathBuf};

pub trait ProfileStore: DrivenPort {
    fn try_create_profile_directory(
        &self,
        profile_root: &Path,
    ) -> Result<ProfileDirectory, ProfileStoreError>;

    fn try_list_profiles(
        &self,
        profile_directory: &ProfileDirectory,
    ) -> Result<Vec<PathBuf>, ProfileStoreError>;

    fn try_remove_profile_directory(
        &self,
        profile_directory: &ProfileDirectory,
    ) -> Result<(), ProfileStoreError>;

    fn try_write_report_file(&self, report_file: &ReportFile) -> Result<(), ProfileStoreError>;
}
