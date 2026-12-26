# gates_coverage_adapter_syntax

The adapter of the coverage that fills the driven port `Parser` over syn and proc-macro2.

It is a crate of the adapters of the coverage, its concept in its `lib.rs`. Its tests are pure unit tests.

## The book

- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)

## The message of syn

syn explains a text that is no Rust in a message, such as "expected `;`", and offers no other fact
beside the line and the column. The error of the adapter contains the error of syn as its own value, and the adapter converts it
into the error of the parser of the core with the line, the column and that message as the field
`foreign_message`, as `docs/STYLE.md` states in "Errors", so the gate shows the reason syn gives.
