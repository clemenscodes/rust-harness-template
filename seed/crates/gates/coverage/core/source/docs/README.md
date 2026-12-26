{{#include ../README.md}}

## The concept

`Source` has the path of a source and its text. The port `reader::Reader` reads a source from its path and opens a report for the gate to decode. Its error `reader::ReaderError` names the path of the source or of the report it cannot read and the kind of the error of the standard library.
