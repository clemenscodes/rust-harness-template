{
  arguments,
  cargo-llvm-cov,
  cargo-nextest,
  coverage,
  craneLibrary,
  endToEnd,
  environment,
  foreignDirectories,
  inputs,
  lib,
  name,
  source,
  tools,
}:
let
  foreignPattern = "/(" + lib.concatStringsSep "|" foreignDirectories + ")/";
  workspace = craneLibrary.crateNameFromCargoToml { cargoToml = "${source}/Cargo.toml"; };
  argumentText = lib.concatMapStrings (argument: " ${lib.escapeShellArg argument}") arguments;
  testCommand = if endToEnd then "test --tests" else "nextest --no-tests=warn";
in
craneLibrary.mkCargoDerivation {
  inherit (workspace) version;
  pname = "coverage-${name}";
  src = source;
  cargoArtifacts = null;
  strictDeps = true;
  doInstallCargoArtifacts = false;
  nativeBuildInputs = [
    cargo-llvm-cov
    cargo-nextest
    coverage
  ]
  ++ tools;
  buildInputs = inputs;
  env = {
    NEXTEST_SHOW_PROGRESS = "counter";
  }
  // environment;
  buildPhaseCargoCommand = ''
    export HOME="$TMPDIR"
    if ! cargo llvm-cov ${testCommand} --locked --no-cfg-coverage --package "${name}" --ignore-filename-regex '${foreignPattern}' --json --output-path report.json${argumentText} 2> >(tee measurement_errors.txt >&2); then
      if ! grep --quiet --fixed-strings "no coverage data found" measurement_errors.txt; then
        exit 1
      fi
      echo "[COVERAGE] no test binary of ${name} carries a coverage mapping, so its report is empty."
      echo '{"data": []}' > report.json
    fi
    tool_coverage < report.json
  '';
  installPhaseCommand = ''
    touch "$out"
  '';
}
