# harbor

The dev shell of the repository, entered with `nix develop`. It holds the Rust toolchain of
`rust-toolchain.toml`, moon, nextest, `cargo-llvm-cov` and LLVM for the coverage, and the tools of
the gates of Nix: statix, deadnix, the formatter of the flake and jq.

On every entry it installs the package `commit_gate` as the hook `commit-msg` of git, and it runs
`moon sync`, because `.moon/workspace.yml` turns the sync of the pipeline off: so the schemas under
`.moon/cache/schemas` that every configuration of moon names in its `$schema` exist.

It holds the rustfmt of `nix/flake/packages/rustfmt` before the toolchain on `PATH` and names it in
`RUSTFMT`, so `rustfmt`, `cargo fmt` and rust-analyzer know the option `assignment_rhs_break` that
`rustfmt.toml` sets, as `docs/TOOLCHAIN.md` states.

It names `test-processes`, the runner of `nix/flake/packages/test_processes`, in
`NATIVE_TEST_RUNNER`, which the `moon.yml` of every native end-to-end crate hands to cargo as its
`CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUNNER`, the runner its check names in Nix.

`.envrc` at the root enters this shell through nix-direnv and watches every `.nix` file under `nix`.
