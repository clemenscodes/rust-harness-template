{
  gawk,
  stdenvNoCC,
  source,
  vocabulary,
}:
stdenvNoCC.mkDerivation {
  name = "error";
  src = source;
  nativeBuildInputs = [
    gawk
    vocabulary
  ];
  dontConfigure = true;
  dontBuild = true;
  doCheck = true;
  checkPhase = ''
    echo '[ERROR] error proves its rules on its fixtures first.'
    (
      cd ${./fixtures}
      tool_vocabulary --tokens ./crates > "$NIX_BUILD_TOP/fixture_tokens"
      awk --field-separator '\t' --file ${./error.awk} "$NIX_BUILD_TOP/fixture_tokens" > "$NIX_BUILD_TOP/fixture_findings" || true
    )
    if ! diff ${./fixtures/expectation.txt} "$NIX_BUILD_TOP/fixture_findings"; then
      echo '[ERROR] the findings of the fixtures differ from nix/flake/checks/error/fixtures/expectation.txt.'
      exit 1
    fi
    echo '[ERROR] error reads the production code of every source under `crates`.'
    tool_vocabulary --tokens ./crates > tokens
    if ! awk --field-separator '\t' --file ${./error.awk} tokens; then
      exit 1
    fi
    echo '[ERROR] every error of the production code belongs to its concept, wraps the concrete error of its port as a typed field and flattens no fault into a text.'
  '';
  installPhase = ''
    touch "$out"
  '';
}
