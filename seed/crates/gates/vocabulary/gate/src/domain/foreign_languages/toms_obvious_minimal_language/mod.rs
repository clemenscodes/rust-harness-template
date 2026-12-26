use gates_vocabulary_language_core_foreign_name::ForeignName;
use gates_vocabulary_language_core_languages::LanguagesError;
use gates_vocabulary_language_core_languages::foreign_languages::ForeignLanguage;
use stack_domain_driven_design_core::anti_corruption_layer::AntiCorruptionLayer;
use stack_domain_driven_design_core::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub(crate) struct TomsObviousMinimalLanguage;

impl Layer for TomsObviousMinimalLanguage {
    type Layer = DomainLayer;
}

impl AntiCorruptionLayer for TomsObviousMinimalLanguage {}

impl TomsObviousMinimalLanguage {
    pub(crate) const NAME: &'static str = "toml";

    const NAMES: &'static [&'static str] = &[
        "Datetime", "de", "DeArray", "DeString", "DeTable", "DeValue", "Float", "message",
        "Spanned", "Table", "toml", "Value",
    ];
}

impl TryFrom<TomsObviousMinimalLanguage> for ForeignLanguage {
    type Error = LanguagesError;

    fn try_from(_: TomsObviousMinimalLanguage) -> Result<Self, Self::Error> {
        let foreign_name_text = TomsObviousMinimalLanguage::NAME;
        let foreign_name = ForeignName::from(foreign_name_text);
        let name_texts = TomsObviousMinimalLanguage::NAMES;
        Self::try_from((foreign_name, name_texts))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_name_in_the_toms_obvious_minimal_language_is_a_name() {
        let toms_obvious_minimal_language = TomsObviousMinimalLanguage;

        let foreign_language = ForeignLanguage::try_from(toms_obvious_minimal_language);

        let error = foreign_language.err();
        let expectation = None;
        assert_eq!(error, expectation);
    }
}
