{
  dependencyTable,
  findutils,
  gawk,
  stdenvNoCC,
  source,
  vocabulary,
}:
stdenvNoCC.mkDerivation {
  name = "layer";
  src = source;
  nativeBuildInputs = [
    dependencyTable
    findutils
    gawk
    vocabulary
  ];
  dontConfigure = true;
  dontBuild = true;
  doCheck = true;
  checkPhase = ''
    echo '[LAYER] layer reads the production code of every source under `crates` and every manifest.'
    tool_vocabulary --tokens ./crates > tokens
    dependency_table > dependencies

    find crates -name Cargo.toml -printf '%h\n' | sort > crate_directories
    while IFS= read -r crate_directory; do
      program_count=0
      if [ -f "$crate_directory/src/main.rs" ]; then
        program_count=1
      fi
      module_count=$(find "$crate_directory/src" -mindepth 1 -maxdepth 1 -type d \( -name domain -or -name application -or -name infrastructure -or -name presentation \) | wc --lines)
      tag_text=""
      if [ -f "$crate_directory/moon.yml" ]; then
        tag_text=$(sed --quiet 's/^tags: \[\(.*\)\]$/\1/p' "$crate_directory/moon.yml" | tr --delete "' ")
      fi
      printf '%s\t%s\t%s\t%s\n' "$crate_directory" "$program_count" "$module_count" "$tag_text"
    done < crate_directories > crate_table

    layer_program='
      function select_path_layer(directory,   segment_count, segments, segment_index, layer) {
        layer = ""
        segment_count = split(directory, segments, "/")
        for (segment_index = 1; segment_index <= segment_count; segment_index += 1) {
          if (segments[segment_index] == "core") {
            layer = "domain"
          } else if (segments[segment_index] == "application") {
            layer = "application"
          } else if (segments[segment_index] == "adapter") {
            layer = "infrastructure"
          } else if (segments[segment_index] == "presentation") {
            layer = "presentation"
          }
        }
        return layer
      }
      function select_crate_layer(directory) {
        if (directory == "crates/stack/domain_driven_design/core") {
          return "declaration"
        }
        if (select_path_layer(directory) != "") {
          return select_path_layer(directory)
        }
        if (module_counts[directory] > 0) {
          return "modules"
        }
        if (program_counts[directory] == 1) {
          return "presentation"
        }
        return "none"
      }
      function select_rank(layer) {
        if (layer == "domain") {
          return 1
        }
        if (layer == "application") {
          return 2
        }
        if (layer == "infrastructure") {
          return 3
        }
        if (layer == "presentation") {
          return 4
        }
        return 0
      }
      FILENAME == "crate_table" {
        crate_directories[$1] = 1
        program_counts[$1] = $2
        module_counts[$1] = $3
        crate_tags[$1] = $4
        next
      }
    '

    finding_count=0
    if ! awk --field-separator '\t' "$layer_program"'
      function select_module_layer(path,   module_text) {
        module_text = path
        sub(/^.*\/src\//, "", module_text)
        sub(/\/.*$/, "", module_text)
        if (module_text == "domain") {
          return "DomainLayer"
        }
        if (module_text == "application") {
          return "ApplicationLayer"
        }
        if (module_text == "infrastructure") {
          return "InfrastructureLayer"
        }
        if (module_text == "presentation") {
          return "PresentationLayer"
        }
        return ""
      }
      function select_type_layer(layer) {
        if (layer == "domain") {
          return "DomainLayer"
        }
        if (layer == "application") {
          return "ApplicationLayer"
        }
        if (layer == "infrastructure") {
          return "InfrastructureLayer"
        }
        if (layer == "presentation") {
          return "PresentationLayer"
        }
        return ""
      }
      {
        if (second_text == "type" && first_text == "Layer" && $5 == "=") {
          inside_binding = 1
        } else if (inside_binding && $5 == ";") {
          inside_binding = 0
          directory = $1
          sub(/^\.\//, "", directory)
          while (directory != "" && directory != "." && !(directory in crate_directories)) {
            sub(/\/?[^\/]*$/, "", directory)
          }
          crate_layer = select_crate_layer(directory)
          if (crate_layer == "declaration") {
            expectation = first_text
          } else if (crate_layer == "modules") {
            expectation = select_module_layer($1)
          } else {
            expectation = select_type_layer(crate_layer)
          }
          if (expectation == "") {
            printf "[LAYER] %s:%s:%s: neither the path of its crate nor its module gives this type a layer, so `%s` cannot be judged.\n", $1, $2, $3, first_text
            finding_count += 1
          } else if (expectation != first_text) {
            printf "[LAYER] %s:%s:%s: `%s` is no layer of this path, whose layer is %s.\n", $1, $2, $3, first_text, expectation
            finding_count += 1
          }
        }
        second_text = first_text
        first_text = $5
      }
      END {
        if (finding_count > 0) {
          printf "[LAYER] %d types name a layer their path does not give them.\n", finding_count
          exit 1
        }
      }
    ' crate_table tokens; then
      finding_count=1
    fi

    if ! awk --field-separator '\t' "$layer_program"'
      $2 == "production" {
        crate_rank = select_rank(select_crate_layer($1))
        dependency_rank = select_rank(select_crate_layer($3))
        if (crate_rank > 0 && dependency_rank > crate_rank) {
          printf "[LAYER] %s/Cargo.toml depends on %s, the %s, and the %s never names an outer layer.\n", $1, $3, select_crate_layer($3), select_crate_layer($1)
          finding_count += 1
        }
      }
      END {
        if (finding_count > 0) {
          printf "[LAYER] %d dependencies point outward, and an inner layer never names an outer one.\n", finding_count
          exit 1
        }
      }
    ' crate_table dependencies; then
      finding_count=1
    fi

    if ! awk --field-separator '\t' "$layer_program"'
      END {
        for (directory in crate_directories) {
          layer = select_crate_layer(directory)
          tag_count = split(crate_tags[directory], tags, ",")
          named_layers = ""
          for (tag_index = 1; tag_index <= tag_count; tag_index += 1) {
            if (tags[tag_index] ~ /^(domain|application|infrastructure|presentation)$/) {
              named_layers = named_layers " " tags[tag_index]
            }
          }
          expectation = ""
          if (select_rank(layer) > 0) {
            expectation = " " layer
          }
          if (layer == "none") {
            printf "[LAYER] %s: no segment core, application, adapter or presentation, no module of a layer under src and no src/main.rs give this crate a layer.\n", directory
            finding_count += 1
          } else if (named_layers != expectation) {
            printf "[LAYER] %s/moon.yml names the layer tags%s, and the path of the crate gives it %s.\n", directory, (named_layers == "" ? " none" : named_layers), (expectation == "" ? "no layer tag" : "the tag" expectation)
            finding_count += 1
          }
        }
        if (finding_count > 0) {
          printf "[LAYER] %d crates carry a tag of a layer their path does not give them, and moon enforces the layers through these tags.\n", finding_count
          exit 1
        }
      }
    ' crate_table; then
      finding_count=1
    fi

    if [ "$finding_count" != 0 ]; then
      exit 1
    fi
    echo "[LAYER] every type names the layer of its path, every crate carries the tag of that layer, and no dependency points outward."
  '';
  installPhase = ''
    touch "$out"
  '';
}
