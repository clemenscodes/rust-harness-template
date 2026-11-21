{
  cargo-llvm-cov,
  cargo-nextest,
  commitGate,
  deadnix,
  formatter,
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
    cargo-llvm-cov
    cargo-nextest
    jq
    deadnix
    formatter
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
    git config hook.commit_gate.command "${commitGate}/bin/commit_gate"
    moon sync > /dev/null
  '';
}
