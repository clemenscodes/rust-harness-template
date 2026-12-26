# gates_vocabulary_language_core_dependencies

The dependencies of the crate of a source: its package identifier and the foreign names and paths
of the crates its production code and its tests depend on, read from its manifest and from the
manifest of the workspace. It declares the port `Decoder`, through which the text of a manifest is
decoded, and its error `decoder::DecoderError`, which names the fault of a manifest with its measured
values: the line, the column and the `foreign_message` of toml for a text that is no TOML, the table that is of the wrong type, the
dependency whose path is no text, the error of a package name that is no identifier and the error
of a dependency table that lists one dependency twice.

It is a crate of the domain of the vocabulary gate, its concept `Dependencies` in its `lib.rs`. It
does no IO and stores no state, and its tests are pure unit tests. A table of dependencies that
names one foreign name twice is refused with its `DependenciesError`.

```
moon run gates_vocabulary_language_core_dependencies:ci
```

## The book

- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
