{
  cratePackage,
  lib,
  name,
  source,
}:
lib.addMetaAttrs { mainProgram = "tool_vocabulary"; } (cratePackage {
  inherit name source;
})
