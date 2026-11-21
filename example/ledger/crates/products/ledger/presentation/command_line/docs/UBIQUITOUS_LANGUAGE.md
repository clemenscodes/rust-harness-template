# The ubiquitous language

| Word | What it means |
|---|---|
| Account | The name of the account the command line posts to, as its argument. |
| Amount | The amount, in minor units, the command line posts, as its argument. |
| Arguments | The module of the arguments of the command line. |
| Balance | The balance of the account the command line prints. |
| Balance Outcome | The balance of the account, or the error that kept the program from it. |
| Compose Balance | Start the runtime and compose the ledger to yield the balance. |
| Ledger Arguments | The arguments of the command line of the ledger. |
| Post Amount | Post the amount to the account through the ledger and yield the balance. |
| Posting Future | The future of the posting the ledger dispatches. |
| Products Ledger Presentation Command Line | The crate products_ledger_presentation_command_line, the command line of the ledger. |
| Program Error | Any error that ends the program with a failure. |
| Report | The stream the program prints the balance to. |
| Respond Exit Code | Respond to the arguments and yield the exit code of the program. |
| Runtime | The runtime of tokio with many threads the program runs the ledger on. |
| Runtime Context | The context of the runtime of tokio the repository of the accounts starts in. |
| Runtime Outcome | The runtime of tokio, or the error that kept the program from starting it. |
| Write Balance | Write the balance to the report or the error to the errors and yield the exit code. |
