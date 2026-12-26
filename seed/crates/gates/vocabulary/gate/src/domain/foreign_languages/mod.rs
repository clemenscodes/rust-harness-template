mod command_line_argument_parser;
mod foreign_crates;
mod procedural_macro2;
pub(super) mod serde;
pub(super) mod standard_library;
mod syntax;
mod tokio;
mod toms_obvious_minimal_language;
mod web;

use crate::domain::foreign_languages::foreign_crates::ForeignCrates;
use gates_vocabulary_language_core_languages::LanguagesError;
use gates_vocabulary_language_core_languages::foreign_languages::ForeignLanguage;
use stack_domain_driven_design_core::layer::{DomainLayer, Layer};
use std::vec::IntoIter;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub(super) struct ForeignLanguages {
    foreign_languages: Vec<ForeignLanguage>,
}

impl Layer for ForeignLanguages {
    type Layer = DomainLayer;
}

impl FromIterator<ForeignLanguage> for ForeignLanguages {
    fn from_iter<ForeignLanguagesType: IntoIterator<Item = ForeignLanguage>>(
        foreign_language_sequence: ForeignLanguagesType,
    ) -> Self {
        let foreign_languages = foreign_language_sequence.into_iter().collect();
        Self { foreign_languages }
    }
}

impl TryFrom<()> for ForeignLanguages {
    type Error = LanguagesError;

    fn try_from(_: ()) -> Result<Self, Self::Error> {
        let foreign_crates = ForeignCrates;
        let foreign_language_outcomes = foreign_crates.compose_foreign_language_outcomes();
        foreign_language_outcomes.into_iter().collect()
    }
}

impl IntoIterator for ForeignLanguages {
    type Item = ForeignLanguage;
    type IntoIter = IntoIter<ForeignLanguage>;

    fn into_iter(self) -> Self::IntoIter {
        let Self { foreign_languages } = self;
        foreign_languages.into_iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_foreign_language_comes_about() {
        let foreign_languages = ForeignLanguages::try_from(());

        let error = foreign_languages.err();
        let expectation = None;
        assert_eq!(error, expectation);
    }
}
