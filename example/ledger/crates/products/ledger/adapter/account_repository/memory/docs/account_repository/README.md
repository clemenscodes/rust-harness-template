# The repository of the accounts

`AccountRepository` reads, adds, saves, changes and deletes accounts by their names, each through
the repository in memory it holds, and its error is the error of that repository: a channel to the
actor that closed.
