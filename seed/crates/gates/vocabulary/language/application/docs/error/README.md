# The errors

Each use case owns its error. The gate refuses with `gate::GateError` and gathers the errors of a run
into `gate::Errors`, every source examined. The press refuses with `press::PressError`. Each error wraps
the error of every port it reaches as a typed field, and no error of a port becomes a text before
the program writes it.

The gate refuses with `gate::GateError::Language`, which names the source, every occurrence of an
identifier its languages do not admit and every defect of the source, one line each, with
`gate::GateError::Terms`, which names the directory of a context and every unused term of it, one line
each, with `gate::GateError::Syntax`, which names the source and wraps the `parser::ParserError`, with
`gate::GateError::Manifest`, which names a manifest and wraps the `decoder::DecoderError`, with
`gate::GateError::Reader`, which wraps the `reader::ReaderError` of a file that cannot be opened or a
directory that cannot be listed, with `gate::GateError::File`, which names a file that cannot be read
and the kind of the error, and with `gate::GateError::SourceAbsence`, which names a directory without a
Rust file under it. The press refuses with `press::PressError::Writer`, which wraps the `writer::WriterError`
of a book that cannot be created or replaced or of a directory whose presence cannot be detected,
and with `press::PressError::Book`, which names a book whose text cannot be written and the kind of the
error. Languages that cannot be formed from the vocabulary are `gate::GateError::Vocabulary` or
`press::PressError::Vocabulary`, with the `languages::LanguagesError`.

Every port declares its own error in its core: `reader::ReaderError` and `parser::ParserError` in
`gates_vocabulary_language_core_language`, `decoder::DecoderError` in
`gates_vocabulary_language_core_dependencies` and `writer::WriterError` in
`gates_vocabulary_language_core_books`. They name the fault with its measured values, the path and
the kind of the error of the standard library, or the line and the column with the library's own
`foreign_message` where it offers no other fact, so the domain never
knows a type of an adapter. The parser over syn converts its own error into the `parser::ParserError`
with the line and the column syn refuses a text at and the message of syn. Every other flaw of a source it hands over as a
`Defect` of the source, each with its line and its column: an identifier with a piece that is no
word with the error of that word, a test attribute that opens no test module at the bottom, and a
comment. The decoder over toml refuses a text that is no TOML with its line, its column and the
message of toml, a
manifest whose dependencies, workspace, package or targets are no table, a package name that is no
text or no identifier, a path of a dependency that is no text, with the name of that dependency,
and a dependency table that lists one dependency twice.
