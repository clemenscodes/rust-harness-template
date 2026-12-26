{
  cargo-nextest,
  deadnix,
  formatter,
  gates,
  git,
  jq,
  llvmPackages_22,
  mkShellNoCC,
  moon,
  nil,
  rust-formatter,
  rust-language-server,
  rustToolchain,
  statix,
  test-processes,
}:
mkShellNoCC {
  name = "harbor";

  packages = [
    rust-formatter
    rust-language-server
    cargo-nextest
    jq
    deadnix
    formatter
    gates
    git
    llvmPackages_22.llvm
    moon
    nil
    rustToolchain
    statix
  ];

  RUSTFMT = "${rust-formatter}/bin/rustfmt";

  NATIVE_TEST_RUNNER = "${test-processes}/bin/test-processes";

  shellHook = ''
    git config hook.commit_gate.event commit-msg
    git config hook.commit_gate.command "${gates}/bin/gates commit"
    moon sync > /dev/null
  '';
}
