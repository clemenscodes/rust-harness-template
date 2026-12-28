# The repository

`AccountRepository` is the driven port that stores the accounts. An adapter fills its one method
`try_change_record(posting)`: it reads the record the posting names, lets the posting change it,
stores the record and yields it, all in one step, so two postings to one account never lose each
other.
