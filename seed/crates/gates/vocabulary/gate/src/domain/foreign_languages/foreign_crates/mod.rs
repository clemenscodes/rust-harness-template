use crate::domain::foreign_languages::command_line_argument_parser::CommandLineArgumentParser;
use crate::domain::foreign_languages::procedural_macro2::ProceduralMacro2;
use crate::domain::foreign_languages::serde::Serde;
use crate::domain::foreign_languages::serde::java_script_object_notation::SerdeJavaScriptObjectNotation;
use crate::domain::foreign_languages::standard_library::StandardLibrary;
use crate::domain::foreign_languages::syntax::Syntax;
use crate::domain::foreign_languages::tokio::Tokio;
use crate::domain::foreign_languages::toms_obvious_minimal_language::TomsObviousMinimalLanguage;
use crate::domain::foreign_languages::web::assembly_binding_generator::WebAssemblyBindingGenerator;
use crate::domain::foreign_languages::web::assembly_binding_generator::futures::WebAssemblyBindingGeneratorFutures;
use gates_vocabulary_language_core_languages::LanguagesError;
use gates_vocabulary_language_core_languages::foreign_languages::ForeignLanguage;
use stack_domain_driven_design_core::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub(super) struct ForeignCrates;

impl Layer for ForeignCrates {
    type Layer = DomainLayer;
}

impl ForeignCrates {
    fn compose_notation_foreign_language_outcomes(
        &self,
    ) -> impl IntoIterator<Item = Result<ForeignLanguage, LanguagesError>> {
        let serde = Serde;
        let serde_java_script_object_notation = SerdeJavaScriptObjectNotation;
        let toms_obvious_minimal_language = TomsObviousMinimalLanguage;
        vec![
            ForeignLanguage::try_from(serde),
            ForeignLanguage::try_from(serde_java_script_object_notation),
            ForeignLanguage::try_from(toms_obvious_minimal_language),
        ]
    }

    fn compose_concurrency_foreign_language_outcomes(
        &self,
    ) -> impl IntoIterator<Item = Result<ForeignLanguage, LanguagesError>> {
        let tokio = Tokio;
        let web_assembly_binding_generator = WebAssemblyBindingGenerator;
        let web_assembly_binding_generator_futures = WebAssemblyBindingGeneratorFutures;
        vec![
            ForeignLanguage::try_from(tokio),
            ForeignLanguage::try_from(web_assembly_binding_generator),
            ForeignLanguage::try_from(web_assembly_binding_generator_futures),
        ]
    }

    fn compose_program_foreign_language_outcomes(
        &self,
    ) -> impl IntoIterator<Item = Result<ForeignLanguage, LanguagesError>> {
        let command_line_argument_parser = CommandLineArgumentParser;
        let procedural_macro2 = ProceduralMacro2;
        let standard_library = StandardLibrary;
        let syntax = Syntax;
        vec![
            ForeignLanguage::try_from(command_line_argument_parser),
            ForeignLanguage::try_from(procedural_macro2),
            ForeignLanguage::try_from(standard_library),
            ForeignLanguage::try_from(syntax),
        ]
    }

    pub(super) fn compose_foreign_language_outcomes(
        &self,
    ) -> impl IntoIterator<Item = Result<ForeignLanguage, LanguagesError>> {
        let notation_foreign_language_outcomes = self.compose_notation_foreign_language_outcomes();
        let concurrency_foreign_language_outcomes = self
            .compose_concurrency_foreign_language_outcomes();
        let program_foreign_language_outcomes = self.compose_program_foreign_language_outcomes();
        let mut foreign_language_outcomes = Vec::new();
        foreign_language_outcomes.extend(notation_foreign_language_outcomes);
        foreign_language_outcomes.extend(concurrency_foreign_language_outcomes);
        foreign_language_outcomes.extend(program_foreign_language_outcomes);
        foreign_language_outcomes
    }
}
