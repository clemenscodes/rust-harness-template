# The posting

`Posting::from((text, minor_unit_count))` is the command that posts an amount, in minor units,
to the account of that name. `account_name` tells an adapter which record it changes, and
`change_record(account_record)` yields the record after the posting. Where there is no record, the
posting opens the account.
