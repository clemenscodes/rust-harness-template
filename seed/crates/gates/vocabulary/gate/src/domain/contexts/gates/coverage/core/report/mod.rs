use crate::domain::foreign_languages::standard_library::StandardLibrary;
use ::gates_vocabulary_language_core_foreign_name::ForeignName;
use ::gates_vocabulary_language_core_language::TermText;
use ::gates_vocabulary_language_core_languages::LanguagesError;
use ::gates_vocabulary_language_core_languages::contexts::Context;
use ::stack_domain_driven_design_core::layer::{DomainLayer, Layer};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub(crate) struct GatesCoverageCoreReportContext;

impl Layer for GatesCoverageCoreReportContext {
    type Layer = DomainLayer;
}

impl GatesCoverageCoreReportContext {
    const DIRECTORY_NAME: &'static str = "gates/coverage/core/report";

    const TERM_TEXTS: &'static [TermText] = &[
        {
            let spelling: &[&str] = &["Gates", "Coverage", "Core", "Report"];
            let definition = "The crate gates_coverage_core_report, the crate of the domain of the coverage that contains the report, its regions by span, and the port of the decoder.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Presence"];
            let definition = "The source presence of a report that reaches a source of the crate under test.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Regions"];
            let definition = "The regions the adapter Java Script Object Notation decodes out of an export, out of its data, out of their files and functions and out of the export regions of a function, in their order.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Paths"];
            let definition = "The path of every source a report has a span of, each path once and in order.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Report"];
            let definition = "The region of every span of every source, the copies of a region taken together into the copy that counts highest, so that a span counts as reached where any copy of it is.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Stored", "Region"];
            let definition = "The region a report has for a span so far, the first copy of its region, which a copy that counts higher replaces.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["First", "Region"];
            let definition = "The region a report records for a span where it has none yet, a copy of the region it reads, because llvm-cov exports a region once for every binary of the tests.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["List", "Paths"];
            let definition = "To list the path of every source a report has a span of, each path once.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Source", "Presence"];
            let definition = "Whether a report contains a region of a source under the source directory of a test build: its presence, or its absence, where every region of the report is in another crate or in the registry, because llvm-cov exports every file of the coverage where none of the sources it is handed has a region.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Source", "Criterion"];
            let definition = "The criterion of a path of a report that is under the source directory of a test build.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Decoder"];
            let definition = "The port that decodes an export of llvm-cov out of an input into a report, and the output of a compilation into its test build.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Decode", "Report"];
            let definition = "To decode a report out of an export.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Input"];
            let definition = "The stream the gate decodes the export out of, and the error of the adapter Java Script Object Notation for an input that cannot be read, which contains that error.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Output"];
            let definition = "The standard output of a program: the stream the gate writes the success text to, and what a program a measurement starts writes there, as the measurement captures it, such as the messages of a compilation, the library directory of the compiler or an export.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Decode", "Test", "Build"];
            let definition = "To decode the test build from the messages of Cargo on the output of a build.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Value"];
            let definition = "The value of a variable of the environment.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Sequence"];
            let definition = "The values of a list one after another, as an iterator yields them, such as the arguments of the program or the words of a command.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Domain"];
            let definition = "The layer of the report, its regions, spans, positions and gaps, the sources, their test boundaries and the sections these decide, and the ports the gate reaches the world through, the decoder, the reader and the parser.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Path"];
            let definition = "The path of a file or a directory: of a source or of a file of an export, as llvm-cov names it, of the source that contains a test boundary, of a report, a profile, a profile directory, a tool, a manifest or an executable; and the path of an attribute as syn parses it, cfg for the test attribute.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Export"];
            let definition = "The text that llvm-cov export writes in the Java Script Object Notation, with the data of every binary of the tests, which a measurement writes into its report file, and the error of the adapter Java Script Object Notation for a text that is no export, which contains the error of serde_json.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["File"];
            let definition = "A file of an export, named by its filename, whose regions the data contains, and the error of a code region whose file index its function lacks, which names that file index and the file count of that function; and the file of syn, the items of a source as syn parses them, whose modules the test module visitor visits.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Report", "File"];
            let definition = "The report a measurement writes, with its path and its export.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Kind"];
            let definition = "The kind of the error of the input of the decoder, as the standard library names it, such as invalid data, which the error of the decoder names.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Message"];
            let definition = "A message of Cargo in JSON on the output of a build, and the error of the decoder for a line of that output that is no such message, which names the line and the column it goes wrong at.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Test", "Executable", "Absence"];
            let definition = "A message or a build that names no test executable, and the error of the decoder for a build without one.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["File", "Index"];
            let definition = "The index of the file of an export region among the filenames of its function.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["File", "Count"];
            let definition = "How many filenames a function of an export has, below which a file index has to be.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Write", "Export", "Error"];
            let definition = "To write the error of a report that is no llvm-cov export, naming the line and the column it goes wrong at.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Write", "Message", "Error"];
            let definition = "To write the error of a line of the output of a build that is no message of Cargo, naming the line and the column it goes wrong at.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Write", "Test", "Executable", "Absence"];
            let definition = "To write the error of a build that made no executable of a test.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Write", "File", "Error"];
            let definition = "To write the error of a region whose file index is past the file indexes of its function.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Write", "Position", "Error"];
            let definition = "To write the error of a position of a region that is no position, naming the path of its source.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Category"];
            let definition = "The part of a text of the Java Script Object Notation that goes wrong, as serde_json classifies its error: its input, its syntax, its data or its end, which the error of the decoder for an export or a message names.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Syntax"];
            let definition = "The category of an error of a text whose syntax is no Java Script Object Notation.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Data"];
            let definition = "The category of an error of a text whose values do not fit the type the decoder reads.";
            TermText::new(spelling, definition)
        },
        {
            let spelling: &[&str] = &["Foreign", "Message"];
            let definition = "The own text serde_json gives an export or a message it refuses, the one fact it offers beside the category, the line and the column, which the error of the decoder stores as the library states it.";
            TermText::new(spelling, definition)
        },
    ];
}

impl TryFrom<GatesCoverageCoreReportContext> for Context {
    type Error = LanguagesError;

    fn try_from(_: GatesCoverageCoreReportContext) -> Result<Self, Self::Error> {
        let directory_name = GatesCoverageCoreReportContext::DIRECTORY_NAME;
        let term_texts = GatesCoverageCoreReportContext::TERM_TEXTS;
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
    fn every_definition_in_the_gates_coverage_core_report_context_is_a_term() {
        let gates_coverage_core_report_context = GatesCoverageCoreReportContext;

        let context = Context::try_from(gates_coverage_core_report_context);

        let error = context.err();
        let expectation = None;
        assert_eq!(error, expectation);
    }
}
