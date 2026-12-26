use gates_vocabulary_language_core_dependencies::decoder;
use stack_domain_driven_design_core::layer::{InfrastructureLayer, Layer};
use std::vec::IntoIter;
use toml::{Table, Value};

#[derive(Clone, Debug, PartialEq)]
pub(super) struct PlatformTables<'manifest> {
    platform_tables: Vec<&'manifest Table>,
}

impl Layer for PlatformTables<'_> {
    type Layer = InfrastructureLayer;
}

impl<'manifest> TryFrom<&'manifest Table> for PlatformTables<'manifest> {
    type Error = decoder::DecoderError;

    fn try_from(target: &'manifest Table) -> Result<Self, Self::Error> {
        let mut platform_tables = Vec::new();
        for platform_value in target.values() {
            let Value::Table(platform_table) = platform_value else {
                return Err(decoder::DecoderError::Target);
            };
            platform_tables.push(platform_table);
        }
        let target_platform_tables = Self { platform_tables };
        Ok(target_platform_tables)
    }
}

impl<'manifest> IntoIterator for PlatformTables<'manifest> {
    type Item = &'manifest Table;
    type IntoIter = IntoIter<&'manifest Table>;

    fn into_iter(self) -> Self::IntoIter {
        let Self { platform_tables } = self;
        platform_tables.into_iter()
    }
}
