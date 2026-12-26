# gates_vocabulary_language_core_books

The books of the contexts, the ubiquitous language of each context as a page and the path that page
belongs at. It declares the port `Writer`, through which a book goes out and the presence of a
directory is detected, and its error `writer::WriterError`, which names the path and the kind of the error
of a file that cannot be created or replaced, of a temporary file that cannot be removed and of a
directory whose presence cannot be detected.

It is a crate of the domain of the vocabulary gate, its concept `Books` in its `lib.rs`. It does no
IO and keeps no state, and its tests are pure unit tests.

```
moon run gates_vocabulary_language_core_books:ci
```

## The book

- [The book](docs/book/README.md)
- [The ubiquitous language](docs/UBIQUITOUS_LANGUAGE.md)
