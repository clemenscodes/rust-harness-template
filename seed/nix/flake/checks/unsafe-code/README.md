# unsafe-code

The gate `nix/build/unsafe-code`. The owner admits `unsafe` in no module, so it refuses `unsafe` in
every source of Rust, the lint `unsafe_code` set in the manifest of any crate, and a manifest of the
workspace that does not forbid `unsafe_code`. A word `unsafe` inside a string is no use of it.
`docs/GATES.md` states what it prints.
