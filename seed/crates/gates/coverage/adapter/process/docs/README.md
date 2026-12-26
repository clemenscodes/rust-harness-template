{{#include ../README.md}}

## The concept

`Process` starts the program of an invocation with its arguments and its variables, captures its output or lets it pass through, and completes with a success or with a failure and its status. A program that cannot start is the `spawner::SpawnerError` of the core, with the program and the kind of the error of the standard library.
