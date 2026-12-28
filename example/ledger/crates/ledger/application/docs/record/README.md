# The record

`AccountRecord` is an account in the language of the application: its name and the count of minor
units of its balance. An adapter stores it and never sees the account of the core. The application
alone translates between the two, through `From` in both directions.
