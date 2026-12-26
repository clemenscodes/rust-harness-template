{{#include ../README.md}}

## The concept

`ProfileDirectory` composes the variable `LLVM_PROFILE_FILE`, which names a profile for every process and binary in the directory, and the path of the profile data the profiles merge into.

The port `profile_store::ProfileStore` creates, lists and removes a profile directory and writes a report file. Its error `profile_store::ProfileStoreError` names the path of the profile directory or of the report file it cannot use and the kind of the error of the standard library.
