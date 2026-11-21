# The posting

`Posting::from((text, minor_unit_count))` is the command that posts an amount, in minor units,
to the account of that name. It is a `Command` of `stack_domain_driven_design_core` on the account:
it adds its amount to the balance and yields the new balance.
