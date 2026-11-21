use crate::Report;
use gates_coverage_core_test_build::TestBuild;
use stack_domain_driven_design_core::layer::{DomainLayer, Layer};
use stack_domain_driven_design_core::value_object::ValueObject;
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy)]
pub enum SourcePresence {
    Presence,
    Absence,
}

impl Layer for SourcePresence {
    type Layer = DomainLayer;
}

impl ValueObject for SourcePresence {}

impl From<(&Report, &TestBuild)> for SourcePresence {
    fn from((report, test_build): (&Report, &TestBuild)) -> Self {
        let source_directory = test_build.compose_source_directory();
        let source_criterion = |path: PathBuf| path.starts_with(&source_directory);
        let mut paths = report.list_paths().into_iter();
        if paths.any(source_criterion) {
            Self::Presence
        } else {
            Self::Absence
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gates_coverage_core_region::Region;
    use gates_coverage_core_span::Span;
    use gates_coverage_core_span::position::Position;

    mod fixture {
        use super::*;

        pub(super) fn region_factory(path_text: &str) -> Region {
            let path = PathBuf::from(path_text);
            let line: usize = 3;
            let start_column: usize = 1;
            let end_column: usize = 2;
            let start_position = Position::try_from((line, start_column)).unwrap();
            let end_position = Position::try_from((line, end_column)).unwrap();
            let span = Span::try_from((path, start_position, end_position)).unwrap();
            let execution_count: usize = 0;
            Region::from((span, execution_count))
        }

        pub(super) fn test_build_factory() -> TestBuild {
            let executable = PathBuf::from("/target/debug/deps/harbor-0a1b");
            let executables = vec![executable];
            let manifest_path = PathBuf::from("/workspace/crates/harbor/Cargo.toml");
            TestBuild::from((executables, manifest_path))
        }
    }

    #[test]
    fn a_report_with_a_region_in_the_source_directory_is_the_presence_of_the_sources() {
        let region = fixture::region_factory("/workspace/crates/harbor/src/lib.rs");
        let package_directory_region = fixture::region_factory(
            "/workspace/crates/lighthouse/src/lib.rs",
        );
        let regions = [region, package_directory_region];
        let report = Report::from_iter(regions);
        let test_build = fixture::test_build_factory();

        let source_presence = SourcePresence::from((&report, &test_build));

        assert_eq!(source_presence, SourcePresence::Presence);
    }

    #[test]
    fn a_report_whose_every_region_lies_in_another_crate_is_the_absence_of_the_sources() {
        let package_directory_region = fixture::region_factory(
            "/workspace/crates/lighthouse/src/lib.rs",
        );
        let regions = [package_directory_region];
        let report = Report::from_iter(regions);
        let test_build = fixture::test_build_factory();

        let source_presence = SourcePresence::from((&report, &test_build));

        assert_eq!(source_presence, SourcePresence::Absence);
    }

    #[test]
    fn a_report_whose_every_region_lies_in_the_registry_is_the_absence_of_the_sources() {
        let package_directory_region = fixture::region_factory(
            "/cargo/registry/src/serde-1.0.0/src/lib.rs",
        );
        let regions = [package_directory_region];
        let report = Report::from_iter(regions);
        let test_build = fixture::test_build_factory();

        let source_presence = SourcePresence::from((&report, &test_build));

        assert_eq!(source_presence, SourcePresence::Absence);
    }

    #[test]
    fn a_region_of_a_sibling_directory_whose_name_extends_the_source_directory_is_no_presence() {
        let package_directory_region = fixture::region_factory(
            "/workspace/crates/harbor/src_old/lib.rs",
        );
        let regions = [package_directory_region];
        let report = Report::from_iter(regions);
        let test_build = fixture::test_build_factory();

        let source_presence = SourcePresence::from((&report, &test_build));

        assert_eq!(source_presence, SourcePresence::Absence);
    }

    #[test]
    fn a_report_without_a_region_is_the_absence_of_the_sources() {
        let report = Report::default();
        let test_build = fixture::test_build_factory();

        let source_presence = SourcePresence::from((&report, &test_build));

        assert_eq!(source_presence, SourcePresence::Absence);
    }
}
