# The account

`Account::from(account_name)` opens an account with a balance of zero. `identity` hands out its
name and `balance` its balance. `post_amount(amount)` returns the account with the amount added to
its balance; a negative amount is a withdrawal.
