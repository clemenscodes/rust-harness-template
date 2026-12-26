use crate::domain::foreign_languages::standard_library::StandardLibrary;
use ::gates_vocabulary_language_core_foreign_name::ForeignName;
use ::gates_vocabulary_language_core_language::TermText;
use ::gates_vocabulary_language_core_languages::LanguagesError;
use ::gates_vocabulary_language_core_languages::contexts::Context;
use ::stack_domain_driven_design_core::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub(crate) struct GatesVocabularyGateContext;

impl Layer for GatesVocabularyGateContext {
    type Layer = DomainLayer;
}

impl GatesVocabularyGateContext {
    const DIRECTORY_NAME: &'static str = "gates/vocabulary/gate";

    const TERM_TEXTS: &'static [TermText] = &[
        {
            let spelling: &[&str] = &["Stack"];
            let definition = "The module of the contexts of the crates of the stack, the technology every product is built from, the crates under crates/stack.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Gates"];
            let definition = "The module of the contexts of the crates of the gates, the vocabulary and the coverage, the crates under crates/gates.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Gate"];
            let definition = "The module of the context of the crate gates_vocabulary_gate, the gate of the vocabulary, beneath the module of the vocabulary.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Rust"];
            let definition = "The language Rust, and the foreign language of the names Rust itself declares.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Context", "Outcomes"];
            let definition = "The outcomes of the contexts of one family of crates, each a context or the error of its definitions.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Vocabulary"];
            let definition = "The crate that defines the contexts of this repository and judges every source against them, and the module of the context of that crate.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Directory"];
            let definition = "The path, relative to crates, of the directory a context covers, as the constant DIRECTORY_NAME of the context states it.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Name"];
            let definition = "An identifier of a foreign language, admitted in exactly its spelling and only where the code uses it, the text that identifies a foreign language, equal to the name of the crate its names come from, and the name of the directory a context covers.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Context"];
            let definition = "The terms of one crate with their definitions, against which the vocabulary judges every source of that crate; the contexts join the foreign languages into the languages the vocabulary judges with.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Command", "Line", "Argument", "Parser"];
            let definition = "The foreign language of the crate clap, the command line argument parser, which parses the command lines of the programs of the workspace.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Domain", "Driven", "Design"];
            let definition = "The module of the context of the crate stack_domain_driven_design_core, whose building blocks of domain-driven design every crate implements.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Coverage"];
            let definition = "The module of the contexts of the crates of the coverage under crates/gates/coverage, the gate that refuses every region a test does not reach.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Serde"];
            let definition = "The foreign language of the crate serde, whose derive reads a structure out of a text.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Serde", "Java", "Script", "Object", "Notation"];
            let definition = "The foreign language of the crate serde_json, which reads the JavaScript Object Notation into a structure of serde.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Standard", "Library"];
            let definition = "The foreign language of the standard library std of Rust, the names the crates use from it, which every context names.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Foreign", "Language"];
            let definition = "A foreign language, the names the crates use from a crate outside the workspace, as the library crate gates_vocabulary_language_core_languages receives it; every one of them is an anti-corruption layer of this crate.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Gates", "Vocabulary", "Gate", "Context"];
            let definition = "The context of this crate, the contexts of the repository and the program that judges every source against them.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Java", "Script", "Object", "Notation"];
            let definition = "The module of the foreign language of the crate serde_json, beneath the foreign language of serde.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Tokio"];
            let definition = "The foreign language of the crate tokio, whose channels and runtime the tests of the actors use through the development dependencies of their crates, and whose runtime and timer run the world in memory natively.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Toms", "Obvious", "Minimal", "Language"];
            let definition = "The foreign language of the crate toml, which decodes the manifests of the crates in Tom's Obvious, Minimal Language for the adapter gates_vocabulary_language_adapter_toms_obvious_minimal_language.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Domain"];
            let definition = "The layer of this crate, the contexts of the repository and the foreign languages of the crates outside the workspace.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Gates", "Coverage"];
            let definition = "The family of the crates of the coverage under crates/gates/coverage, the gate that refuses every region a test does not reach, whose name begins the name of each of its crates and of their contexts.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Span"];
            let definition = "The module of the context of the crate gates_coverage_core_span, beneath the module of the core of the coverage.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Build"];
            let definition = "The module of the context of the crate gates_coverage_core_test_build, beneath the module of the test of the core of the coverage.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Region"];
            let definition = "The module of the context of the crate gates_coverage_core_region, beneath the module of the core of the coverage.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Report"];
            let definition = "The module of the context of the crate gates_coverage_core_report, beneath the module of the core of the coverage.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Boundaries"];
            let definition = "The module of the context of the crate gates_coverage_core_test_boundaries, beneath the module of the test of the core of the coverage.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Invocation"];
            let definition = "The module of the context of the crate gates_coverage_core_invocation, beneath the module of the core of the coverage.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Profile"];
            let definition = "The module of the contexts of the crates of the profile of the coverage, gates_coverage_core_profile_directory and gates_coverage_core_profile_tools, beneath the module of the core of the coverage.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Gaps"];
            let definition = "The module of the context of the crate gates_coverage_core_gaps, beneath the module of the core of the coverage.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Compiler"];
            let definition = "The module of the context of the crate gates_coverage_core_compiler, beneath the module of the core of the coverage.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Mapping", "Presence"];
            let definition = "The module of the context of the crate gates_coverage_core_mapping_presence, beneath the module of the core of the coverage.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Measurement"];
            let definition = "The module of the context of the crate gates_coverage_application_measurement, beneath the module of the application of the coverage.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["File", "System"];
            let definition = "The module of the context of the crate gates_coverage_adapter_file_system, beneath the module of the adapters of the coverage.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Compose", "Coverage", "Context", "Outcomes"];
            let definition = "To compose the outcome of every context of the crates of the coverage: its application, its program and, through the functions below, its adapters and its core.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Compose", "Coverage", "Adapter", "Context", "Outcomes"];
            let definition = "To compose the outcome of every context of the adapters of the coverage: the file system, the JavaScript Object Notation, the process and the syntax.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Compose", "Coverage", "Core", "Context", "Outcomes"];
            let definition = "To compose the outcome of every context of the crates of the core of the coverage about the measurement: the compiler, the gaps, the invocation, the mapping presence, the profile directory and the profile tools.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Compose", "Coverage", "Report", "Context", "Outcomes"];
            let definition = "To compose the outcome of every context of the crates of the core of the coverage about the report: the region, the report, the report file, the source, the span, the test boundaries and the test build.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Stack", "Domain", "Driven", "Design", "Core", "Context"];
            let definition = "The context of the crate stack_domain_driven_design_core, the building blocks of domain-driven design as traits.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Exit"];
            let definition = "The module of the context of a crate named for the exit of a program.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Memory"];
            let definition = "The module of the context of an adapter named for the memory of the process it keeps its state in.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Line"];
            let definition = "The module of the context of a crate named for a line of text.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Adapter"];
            let definition = "The module of the contexts of the adapters of one part of the workspace, each beneath the directory named for the port it fills.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Platform"];
            let definition = "The module of the contexts of the platforms a program runs on.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Tool"];
            let definition = "The module of the contexts of the tools of the workspace, programs beside the products such as the vocabulary and the coverage.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Shared", "Kernel"];
            let definition = "The module of the contexts of the crates every bounded context of a family shares.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Web"];
            let definition = "The module of the context of a crate for the web, named for the web that crate runs on.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Core"];
            let definition = "The module of the contexts of the crates of the domain of a family.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Input"];
            let definition = "The module of the context of a crate named for the input of a program.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Application"];
            let definition = "The module of the context of the application of a family, the one library of its use cases.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Item"];
            let definition = "The module of the context of a crate named for an item.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Reason"];
            let definition = "The module of the context of a crate named for a reason.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Session"];
            let definition = "The module of the context of a crate named for a session.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Text"];
            let definition = "The module of the context of a crate named for a text.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Procedural", "Macro2"];
            let definition = "The foreign language of the crate proc-macro2, whose tokens of Rust syn parses for the adapter gates_vocabulary_language_adapter_syntax and the adapter gates_coverage_adapter_syntax.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Web", "Assembly", "Binding", "Generator"];
            let definition = "The foreign language of the crate wasm-bindgen, the values of JavaScript and their conversions in WebAssembly.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Futures"];
            let definition = "The name of the directory of the foreign language of the crate wasm-bindgen-futures, beneath the foreign language of wasm-bindgen.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Web", "Assembly", "Binding", "Generator", "Futures"];
            let definition = "The foreign language of the crate wasm-bindgen-futures, which turns a promise of JavaScript into a future of Rust and spawns a future in a page, so an actor runs there.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Test"];
            let definition = "The name of the directory of the foreign language of the crate wasm-bindgen-test, beneath the foreign language of wasm-bindgen.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Assembly", "Binding", "Generator"];
            let definition = "The module of the foreign language of the crate wasm-bindgen of the web, with the foreign languages of its futures and its test beneath it.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["System"];
            let definition = "The module of the foreign language of the crate web-sys of the web.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Source"];
            let definition = "The module of the contexts of the adapters of a port named for the source something is read from.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["File"];
            let definition = "The module of the context of an adapter named for the file system it reads from and writes to.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Process"];
            let definition = "The module of the context of an adapter named for the processes it starts.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Command", "Line"];
            let definition = "The module of the context of a program named for its command line.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Syntax"];
            let definition = "The foreign language of the crate syn, which parses the syntax of the sources of Rust for the adapter gates_vocabulary_language_adapter_syntax and the adapter gates_coverage_adapter_syntax.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Notation"];
            let definition = "A written form of data, the kind of work a group of foreign languages serves.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Program"];
            let definition = "The work every program does whatever it shows, the kind of work a group of foreign languages serves.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Compose", "Language", "Context", "Outcomes"];
            let definition = "To compose the outcome of every context of the crates of the language of the vocabulary gate: its core, its application, its adapters and its command line.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Compose", "Repository", "Context", "Outcomes"];
            let definition = "To compose the outcome of every context of the tools of this repository.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Compose", "Context", "Outcomes"];
            let definition = "To compose the outcome of every context of this repository.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Foreign", "Crate"];
            let definition = "A crate outside the workspace that the crates use, whose names its foreign language admits.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Compose", "Notation", "Foreign", "Language", "Outcomes"];
            let definition = "To compose the outcome of every foreign language of the crates that read and write data in a written form.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Compose", "Program", "Foreign", "Language", "Outcomes"];
            let definition = "To compose the outcome of every foreign language of the crates whose work every program does.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Compose", "Concurrency", "Foreign", "Language", "Outcomes"];
            let definition = "To compose the outcome of every foreign language of the crates that run the work of a program side by side: its channels, its wakers, its pool of threads and its runtime.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Concurrency"];
            let definition = "The work of a program that runs side by side, whose foreign languages are the crates of its channels, its wakers, its pool of threads and its runtime.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Compose", "Foreign", "Language", "Outcomes"];
            let definition = "To compose the outcome of every foreign language of every foreign crate.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Actor"];
            let definition = "The module of the context of an adapter named for the actor it is.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Library"];
            let definition = "The module of the context of a crate named for the library it is.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Path"];
            let definition = "The module of the context of a crate named for a path.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Mode"];
            let definition = "The module of the contexts of the adapters of a mode of a program.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Presentation"];
            let definition = "The module of the contexts of the presentations of a family, its programs.";
            TermText::new(spelling, definition)
        },
    ];
}

impl TryFrom<GatesVocabularyGateContext> for Context {
    type Error = LanguagesError;

    fn try_from(_: GatesVocabularyGateContext) -> Result<Self, Self::Error> {
        let directory_name = GatesVocabularyGateContext::DIRECTORY_NAME;
        let term_texts = GatesVocabularyGateContext::TERM_TEXTS;
        let standard_library_name = StandardLibrary::NAME;
        let foreign_name = ForeignName::from(standard_library_name);
        let foreign_names = vec![foreign_name];
        Self::try_from((directory_name, term_texts, foreign_names))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_definition_in_the_gates_vocabulary_gate_context_is_a_term() {
        let gates_vocabulary_gate_context = GatesVocabularyGateContext;

        let context = Context::try_from(gates_vocabulary_gate_context);

        let error = context.err();
        let expectation = None;
        assert_eq!(error, expectation);
    }
}
