# error

The gate `error` (owner, 2026-12-25), the same in carte, gta, igris, sous and the seed of
rust-harness-template. It reads what `tool_vocabulary --tokens` prints for the production code of
every source under `crates`, so without the test modules, and enforces the rules of errors of
`docs/STYLE.md`: every concept owns its error, an error wraps the concrete error of a port as a
typed field, and no fault is ever flattened into a text.

An error type is a struct or an enum named `Error` or ending in `Error`, or any struct or enum in a
module `error`, that is a file under a directory `error` or a file `error.rs` below `src`, or an
inline `mod error`. The gate refuses:

- every type named `Error`, a struct, an enum, a trait or a type alias of its own, since such an
  error belongs to no concept; the associated type `type Error = ReaderError;` that the
  implementation of a trait such as `TryFrom` demands names a concept error and is admitted;
- every `use` of `crate::Error`, `crate::error::Error`, `self::Error`, `super::Error` or
  `super::error::Error`, alone, in a group or under an alias, and every path `crate::Error` or
  `crate::error::Error`;
- a field of an error type named `reason`, `error_text`, `description`, `message`,
  `error_message` or `reason_text`, or whose name ends in `_description`;
- a field of an error type, named or a field of a tuple, whose type is `Box`, `Arc` or `Rc` of a
  `dyn` error, or a type of `anyhow` or `eyre`;
- a field of any struct or enum whose type is the erased error
  `stack_domain_driven_design_core::adapter::error::Error`, under any path or alias a `use` of the
  file gives it;
- a text made from an error that goes into a field or a variant of any type, logs included:
  `.to_string()` called on an error, or `format!` that writes an error, by argument or by a capture
  such as `{error}` in its text, where the text initializes a field, `error_text:
  error.to_string()`, is the argument of a variant or a tuple struct, `Err(format!(...))`, is the
  result of `map_err`, `ok_or` or `ok_or_else`, or is bound by `let` and then used in one of those
  ways in the same function, and `map_err(ToString::to_string)`; a text that initializes the field
  `foreign_message`, by name or by shorthand, is admitted, since `docs/STYLE.md` admits a library's
  own text there where the library offers nothing else, and a field of any other name is refused;
- `io::Error::other` and `io::Error::new`, under any path a `use` gives them, which make an io
  error out of a text.

An error is a binding named `error` or ending in `_error`, and every binding of the same file that
an `Err(...)` pattern or a `map_err(|...|` closure names. A function that takes a `Formatter` is a
`Display`, which is where an error becomes a text, so the rules on texts let it through. A text that
goes out to a person is fine as well: `write!`, `writeln!`, `eprintln!` or `print!` to a stream, and
a body at the edge of HTTP, so a text passed to a function or pushed into a list is let through. A
field with a measured input value, such as `name_text: String` with the text a check met, is fine,
since the gate finds only the names above.

A `use` followed by `<` is the precise capturing of `impl Trait + use<'_>` and no `use` statement,
and the resolution of a path through the aliases of the `use` statements stops at a name it has
already met, so an alias that names itself ends it.

Every finding names the file, the line and the field or the binding. The gate lists every finding,
then the count of findings per crate, before it fails.

Before it reads the tree, the gate runs the program over the sources under `fixtures` and compares
its findings with `fixtures/expectation.txt`. The fixture `refusal` contains a case of every rule and
the values that are fine, the fixtures `rule_type`, `rule_use`, `rule_group`, `rule_reason`,
`rule_opaque` and `rule_text` each one form the gate finds, `rule_text` with the fields
`foreign_text` and `foreign_messages` beside the admitted name, and `rule_admitted` a concept error,
an associated type, a `Display`, a text sunk into `foreign_message` by `to_string`, by a `let` and
by `format!`, a text and a test module, which it admits. The fixture `edge`
contains the precise capturing `impl Iterator<Item = u8> + use<'_>`, an alias that names itself,
the plain `Error` in every form, and the texts that go out to a person.

The program is `error.awk`, so it runs without Nix as well:

```
tool_vocabulary --tokens ./crates | awk --field-separator '\t' --file nix/flake/checks/error/error.awk
```
