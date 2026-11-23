import json, os, sys
root = sys.argv[1]
spec = json.load(open(sys.argv[2]))
base = f"{root}/crates/gates/vocabulary/gate/src/domain/contexts"
def camel(directory):
    return "".join(part.capitalize() for segment in directory.split("/") for part in segment.split("_"))
def rust_string(text):
    return json.dumps(text)
for directory, terms in spec.items():
    name = camel(directory) + "Context"
    snake = directory.replace("/", "_")
    blocks = []
    for spelling, definition in terms:
        words = ", ".join(rust_string(w) for w in spelling.split(" "))
        line = f'            let spelling: &[&str] = &[{words}];'
        if len(line) > 100:
            inner = "".join(f'                {rust_string(w)},\n' for w in spelling.split(" "))
            line = f'            let spelling: &[&str] = &[\n{inner}            ];'
        blocks.append(f'''        {{
{line}
            let definition = {rust_string(definition)};
            TermText::new(spelling, definition)
        }},
''')
    text = f'''use crate::domain::foreign_languages::standard_library::StandardLibrary;
use ::gates_vocabulary_language_core_foreign_name::ForeignName;
use ::gates_vocabulary_language_core_language::TermText;
use ::gates_vocabulary_language_core_languages::Error;
use ::gates_vocabulary_language_core_languages::contexts::Context;
use ::stack_domain_driven_design_core::layer::{{DomainLayer, Layer}};

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Copy, Default)]
pub(crate) struct {name};

impl Layer for {name} {{
    type Layer = DomainLayer;
}}

impl {name} {{
    const DIRECTORY_NAME: &'static str = "{directory}";

    const TERM_TEXTS: &'static [TermText] = &[
{"".join(blocks)}    ];
}}

impl TryFrom<{name}> for Context {{
    type Error = Error;

    fn try_from(_: {name}) -> Result<Self, Self::Error> {{
        let directory_name = {name}::DIRECTORY_NAME;
        let term_texts = {name}::TERM_TEXTS;
        let standard_library_name = StandardLibrary::NAME;
        let foreign_name = ForeignName::from(standard_library_name);
        let foreign_names = vec![foreign_name];
        Self::try_from((directory_name, term_texts, foreign_names))
    }}
}}

#[cfg(test)]
mod tests {{
    use super::*;

    #[test]
    fn every_definition_in_the_{snake}_context_is_a_term() {{
        let context = {name};

        let outcome = Context::try_from(context);

        let error = outcome.err();
        let expectation = None;
        assert_eq!(error, expectation);
    }}
}}
'''
    path = f"{base}/{directory}"
    os.makedirs(path, exist_ok=True)
    open(f"{path}/mod.rs", "w").write(text)
    print(name)
