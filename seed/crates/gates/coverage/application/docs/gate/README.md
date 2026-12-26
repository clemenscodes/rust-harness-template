# The gate

The gate `gate::Gate` answers the query `gate::ReportJudgment` through its
`SynchronousQueryHandler`. The query names where the report is: `ReportJudgment::File` at a path,
which the reader opens, or `ReportJudgment::Input` on an input, such as the standard input. The gate
decodes the report, reads every source it names, parses the test boundaries of each and forms the
gaps of the report outside them, every region no test reaches outside a test module and outside a
`src/main.rs`.

It answers with a `gate::Judgment`. Its `outcome` is `Outcome::Success` where no gap remains and
`Outcome::Error` otherwise, and it reads as the success text or as a line for every gap.

The gate has its own `gate::GateError`, which wraps the error of each port it reaches as a typed field:
`gate::GateError::Reader` with the `reader::ReaderError` for a report file or a source that cannot be read,
`gate::GateError::Decoder` with the `decoder::DecoderError` for a report the decoder refuses, and
`gate::GateError::Parser` with the `parser::ParserError` for a source that is no Rust. No error of a port
becomes a text before the program writes it.

The judgment only reads, so it is a query.
