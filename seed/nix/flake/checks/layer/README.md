# layer

The check `layer`. It binds the crates to the layers of `docs/ARCHITECTURE.md`, and the layer of a
crate follows from its path alone, without a table of exceptions:

- the last segment of the path of the crate that is `core`, `application`, `adapter` or
  `presentation` gives it the domain, the application, the infrastructure or the presentation;
- a crate whose path contains none of them and whose `src` contains the modules `domain`, `application`,
  `infrastructure` or `presentation` gives every type the layer of its module, and the crate
  has no tag of a layer, as `gates_vocabulary_gate` does;
- a crate whose path contains none of them and that is a program, with a `src/main.rs`, is the
  presentation, as `gates_coverage_command_line` is;
- `stack_domain_driven_design_core` declares the layers and is judged by none of them.

A type names its layer in `type Layer = ...;`, read from what `tool_vocabulary --tokens` prints,
and that layer must be the layer of its crate. Every crate has the tag of its layer in its
`moon.yml`, because moon enforces the layers through these tags in `.moon/workspace.yml`. A
production dependency on a crate of an outer layer is refused; the development dependencies are
judged by moon through the same tags. A crate that no rule gives a layer is refused as well.
