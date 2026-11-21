use clap::Parser;
use products_ledger_adapter_account_repository_memory::AccountRepository;
use products_ledger_application::balance::Balance;
use products_ledger_application::ledger::Ledger;
use products_ledger_application::posting::Posting;
use stack_domain_driven_design_core::command::CommandHandler;
use stack_domain_driven_design_core::layer::{Layer, PresentationLayer};
use std::error;
use std::io::{self, Write};
use std::process::ExitCode;
use tokio::runtime::{Builder, Runtime};

type ProgramError = Box<dyn error::Error + Send + Sync>;

#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Parser)]
#[command(
    name = "products_ledger_presentation_command_line",
    about = "Posts an amount to an account of the ledger and prints the balance of the account"
)]
pub(crate) struct LedgerArguments {
    #[arg(long)]
    account: String,
    #[arg(long, allow_hyphen_values = true)]
    amount: i64,
}

impl Layer for LedgerArguments {
    type Layer = PresentationLayer;
}

impl LedgerArguments {
    fn try_post_amount(runtime: Runtime, posting: Posting) -> Result<Balance, ProgramError> {
        let runtime_context = runtime.enter();
        let ledger_outcome = AccountRepository::try_from(())
            .map(Ledger::from)
            .map_err(ProgramError::from);
        drop(runtime_context);
        ledger_outcome.and_then(|ledger| {
            let posting_future = ledger.dispatch_command(posting);
            let balance_outcome = runtime.block_on(posting_future);
            balance_outcome.map_err(ProgramError::from)
        })
    }

    fn try_compose_balance(&self) -> Result<Balance, ProgramError> {
        let Self { account, amount } = self;
        let posting = Posting::from((account.clone(), *amount));
        let runtime_outcome = Builder::new_multi_thread().build();
        runtime_outcome
            .map_err(ProgramError::from)
            .and_then(|runtime| Self::try_post_amount(runtime, posting))
    }

    fn try_write_balance<Report: Write, Errors: Write>(
        balance_outcome: Result<Balance, ProgramError>,
        mut report: Report,
        mut errors: Errors,
    ) -> io::Result<ExitCode> {
        match balance_outcome {
            Ok(balance) => writeln!(report, "{balance}").map(|()| ExitCode::SUCCESS),
            Err(error) => writeln!(errors, "products_ledger_presentation_command_line: {error}")
                .map(|()| ExitCode::FAILURE),
        }
    }

    pub(crate) fn try_respond_exit_code<Report: Write, Errors: Write>(
        &self,
        report: Report,
        errors: Errors,
    ) -> io::Result<ExitCode> {
        let balance_outcome = self.try_compose_balance();
        Self::try_write_balance(balance_outcome, report, errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_posting_prints_the_balance_of_the_account_and_succeeds() {
        let ledger_arguments = LedgerArguments::parse_from([
            "products_ledger_presentation_command_line",
            "--account",
            "cash",
            "--amount",
            "-1250",
        ]);
        let mut report = Vec::new();
        let mut errors = Vec::new();

        let exit_code = ledger_arguments
            .try_respond_exit_code(&mut report, &mut errors)
            .unwrap();

        assert_eq!(exit_code, ExitCode::SUCCESS);
        assert_eq!(String::from_utf8(report).unwrap(), "-1250\n");
        assert_eq!(String::from_utf8(errors).unwrap(), "");
    }

    #[test]
    fn an_error_is_printed_to_the_errors_and_fails() {
        let error = ProgramError::from("the repository is gone");
        let balance_outcome = Err(error);
        let mut report = Vec::new();
        let mut errors = Vec::new();

        let exit_code = LedgerArguments::try_write_balance(
            balance_outcome,
            &mut report,
            &mut errors,
        )
        .unwrap();

        let expectation = "products_ledger_presentation_command_line: the repository is gone\n";
        assert_eq!(exit_code, ExitCode::FAILURE);
        assert_eq!(String::from_utf8(report).unwrap(), "");
        assert_eq!(String::from_utf8(errors).unwrap(), expectation);
    }
}
