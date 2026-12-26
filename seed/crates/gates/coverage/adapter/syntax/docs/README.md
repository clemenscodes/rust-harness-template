{{#include ../README.md}}

## The concept

`Syntax` parses a source with syn, so an attribute or a brace inside a string or a comment opens and closes nothing, and visits every inline module `tests` that the attribute `#[cfg(test)]` precedes, at any depth, for its test boundary. A source that is not Rust is an error with its path, the line and the column where syn rejects it and the error of syn, which the adapter converts into the `parser::ParserError` of the core, with the message of syn as its `foreign_message`.
