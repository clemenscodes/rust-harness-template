# products_ledger_core_amount

The amount of money a ledger counts. `Amount` in `lib.rs` is a `ValueObject` of
`stack_domain_driven_design_core` that holds a signed count of the minor units of a currency, such
as cents, so a debit is a negative amount and no amount is ever rounded.

It belongs to the layer of the domain and carries the tags `ledger` and `domain`. It declares no
port. Its tests are pure unit tests, run by `cargo nextest run --profile debug -p products_ledger_core_amount`.

## The book

- [The amount](docs/amount/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
