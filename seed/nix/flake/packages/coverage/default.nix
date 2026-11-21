{
  cratePackage,
  lib,
  name,
  source,
}:
lib.addMetaAttrs { mainProgram = "tool_coverage"; } (cratePackage {
  inherit name source;
})
