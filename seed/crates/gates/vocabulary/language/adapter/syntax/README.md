# gates_vocabulary_language_adapter_syntax

The adapter of the port `Parser` over syn. It parses a source of Rust into the occurrences of the
identifiers its production code and its test code name and declare, the tokens of its production
code, and its defects: a test attribute in front of the test module, a comment and an identifier
of no words. A text that is no Rust is the `parser::ParserError` of the core with its line and its column.

It is an adapter of the infrastructure of the vocabulary gate, its concept `Syntax` in its
`lib.rs`. Its tests parse sources they contain as text.

```
moon run gates_vocabulary_language_adapter_syntax:ci
```

## The book

- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)

## The message of syn

syn explains a text that is no Rust in a message, such as "expected `;`", and offers no other fact
beside the line and the column. The error of the adapter contains the error of syn as its own value, and the adapter converts it
into the error of the parser of the core with the line, the column and that message as the field
`foreign_message`, as `docs/STYLE.md` states in "Errors", so the gate shows the reason syn gives.
