mod arguments;

use arguments::LedgerArguments;
use clap::Parser;
use std::io::{self, stderr, stdout};
use std::process::ExitCode;

fn main() -> io::Result<ExitCode> {
    let ledger_arguments = LedgerArguments::parse();
    let report = stdout();
    let errors = stderr();
    ledger_arguments.try_respond_exit_code(report, errors)
}
