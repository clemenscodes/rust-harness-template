{{#include ../README.md}}

## The concept

`Report` keeps one region for every span. A region that llvm-cov exports once for every binary of the tests counts as reached where any of its copies is, so the report keeps the higher count of two regions of one span. It lists the paths of its sources, which the gate reads to find their test modules.

The port `decoder::Decoder` decodes a report from the export of llvm-cov and a test build from the messages of Cargo. Its error `decoder::DecoderError` names the fault with its measured values: the kind of an error of the input, the `decoder::Category`, the line and the column where an export or a message goes wrong with the message of the library as its `foreign_message`, a test executable absence, a file index past the files of its function, and the error of a position or of a span with its path.
