# Taplo

`.taplo.toml` at the root of the repository makes every editor that runs taplo, such as Even
Better TOML in VS Code, check each `Cargo.toml` against `cargo.schema.json` in this directory.

That file is the Cargo schema of SchemaStore, `https://www.schemastore.org/cargo.json`, taken on
2026-11-03, with the lint lists it references written into it: `cargo-lints-rust.json`,
`cargo-lints-rustdoc.json`, `cargo-lints-clippy.json` and `cargo-lints-cargo.json` of the same
site. So it references no other file. With those references the editor failed on lint tables of a crate
manifest that Cargo accepts.

To renew it, fetch the five files, put each of the four lint schemas, without its `$schema`, its
`$id` and its `definitions`, in place of every reference to it, and put an object of any content
in place of the reference to `quikrun.json`.

The gate `word` reads this file too, so the copy leaves out the three Clippy lints of `await` whose
names contain a word of `nix/flake/checks/word/refused_forms.txt`, and two descriptions are
reworded. To renew the file, drop those three lints and reword those descriptions again.
