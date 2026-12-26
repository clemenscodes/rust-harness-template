# The outputs

Every output of the flake is a row of this table, and the gate `outputs` refuses a flake and a table
that do not state the same thing. An output that is added and not recorded here fails, and so does a
row that names an output that is gone.

| Output | Kind | What it is |
|---|---|---|
| `adapter` | check | a crate that reaches an adapter |
| `book` | check | the books of the crates |
| `comment` | check | a comment in code |
| `crate-name` | check | a crate not named for its path |
| `deadnix` | check | a binding of Nix that nothing reads |
| `dependencies` | check | a `dependsOn` that differs from the manifest |
| `format` | check | a Nix file nixfmt would change |
| `interface` | check | an import that breaks the interface of a layer |
| `layer` | check | a type in the wrong layer, and a dependency that points outward |
| `outputs` | check | this table |
| `participle` | check | a term whose head is a participle |
| `pipeline` | check | a check and a task of moon that do not match |
| `rustfmt` | check | a source rustfmt would change |
| `shell` | check | a shell script shellcheck refuses |
| `sibling` | check | two siblings that share their first word |
| `error` | check | an error that belongs to no concept or flattens a fault into a text, against `docs/STYLE.md` |
| `signature` | check | a signature or a number against `docs/STYLE.md` |
| `statix` | check | a lint of statix |
| `test` | check | a unit test that touches infrastructure, a decision in a `main` |
| `ubiquitous-language` | check | a book of terms that differs from its vocabulary |
| `unsafe-code` | check | `unsafe` outside the admitted module |
| `unused-term` | check | a term nothing spells |
| `verb` | check | a function named for a thing that is no getter |
| `word` | check | a refused word in a name |
| `gates_coverage_adapter_file_system` | check | the crate `gates_coverage_adapter_file_system`, built and tested |
| `gates_coverage_adapter_java_script_object_notation` | check | the crate `gates_coverage_adapter_java_script_object_notation`, built and tested |
| `gates_coverage_adapter_process` | check | the crate `gates_coverage_adapter_process`, built and tested |
| `gates_coverage_adapter_syntax` | check | the crate `gates_coverage_adapter_syntax`, built and tested |
| `gates_coverage_application` | check | the crate `gates_coverage_application`, built and tested |
| `gates_coverage_command_line` | check | the crate `gates_coverage_command_line`, built and tested |
| `gates_coverage_core_compiler` | check | the crate `gates_coverage_core_compiler`, built and tested |
| `gates_coverage_core_gaps` | check | the crate `gates_coverage_core_gaps`, built and tested |
| `gates_coverage_core_invocation` | check | the crate `gates_coverage_core_invocation`, built and tested |
| `gates_coverage_core_mapping_presence` | check | the crate `gates_coverage_core_mapping_presence`, built and tested |
| `gates_coverage_core_profile_directory` | check | the crate `gates_coverage_core_profile_directory`, built and tested |
| `gates_coverage_core_profile_tools` | check | the crate `gates_coverage_core_profile_tools`, built and tested |
| `gates_coverage_core_region` | check | the crate `gates_coverage_core_region`, built and tested |
| `gates_coverage_core_report` | check | the crate `gates_coverage_core_report`, built and tested |
| `gates_coverage_core_source` | check | the crate `gates_coverage_core_source`, built and tested |
| `gates_coverage_core_span` | check | the crate `gates_coverage_core_span`, built and tested |
| `gates_coverage_core_test_boundaries` | check | the crate `gates_coverage_core_test_boundaries`, built and tested |
| `gates_coverage_core_test_build` | check | the crate `gates_coverage_core_test_build`, built and tested |
| `gates_vocabulary_gate` | check | the crate `gates_vocabulary_gate`, built and tested |
| `gates_vocabulary_language_adapter_command_line` | check | the crate `gates_vocabulary_language_adapter_command_line`, built and tested |
| `gates_vocabulary_language_adapter_file_system` | check | the crate `gates_vocabulary_language_adapter_file_system`, built and tested |
| `gates_vocabulary_language_adapter_syntax` | check | the crate `gates_vocabulary_language_adapter_syntax`, built and tested |
| `gates_vocabulary_language_adapter_toms_obvious_minimal_language` | check | the crate `gates_vocabulary_language_adapter_toms_obvious_minimal_language`, built and tested |
| `gates_vocabulary_language_application` | check | the crate `gates_vocabulary_language_application`, built and tested |
| `gates_vocabulary_language_core_books` | check | the crate `gates_vocabulary_language_core_books`, built and tested |
| `gates_vocabulary_language_core_dependencies` | check | the crate `gates_vocabulary_language_core_dependencies`, built and tested |
| `gates_vocabulary_language_core_foreign_name` | check | the crate `gates_vocabulary_language_core_foreign_name`, built and tested |
| `gates_vocabulary_language_core_language` | check | the crate `gates_vocabulary_language_core_language`, built and tested |
| `gates_vocabulary_language_core_languages` | check | the crate `gates_vocabulary_language_core_languages`, built and tested |
| `stack_domain_driven_design_adapter_repository_memory` | check | the crate `stack_domain_driven_design_adapter_repository_memory`, built and tested |
| `stack_domain_driven_design_core` | check | the crate `stack_domain_driven_design_core`, built and tested |
| `vocabulary-gates_coverage_adapter_file_system` | check | the identifiers of the crate `gates_coverage_adapter_file_system` against its languages |
| `vocabulary-gates_coverage_adapter_java_script_object_notation` | check | the identifiers of the crate `gates_coverage_adapter_java_script_object_notation` against its languages |
| `vocabulary-gates_coverage_adapter_process` | check | the identifiers of the crate `gates_coverage_adapter_process` against its languages |
| `vocabulary-gates_coverage_adapter_syntax` | check | the identifiers of the crate `gates_coverage_adapter_syntax` against its languages |
| `vocabulary-gates_coverage_application` | check | the identifiers of the crate `gates_coverage_application` against its languages |
| `vocabulary-gates_coverage_command_line` | check | the identifiers of the crate `gates_coverage_command_line` against its languages |
| `vocabulary-gates_coverage_core_compiler` | check | the identifiers of the crate `gates_coverage_core_compiler` against its languages |
| `vocabulary-gates_coverage_core_gaps` | check | the identifiers of the crate `gates_coverage_core_gaps` against its languages |
| `vocabulary-gates_coverage_core_invocation` | check | the identifiers of the crate `gates_coverage_core_invocation` against its languages |
| `vocabulary-gates_coverage_core_mapping_presence` | check | the identifiers of the crate `gates_coverage_core_mapping_presence` against its languages |
| `vocabulary-gates_coverage_core_profile_directory` | check | the identifiers of the crate `gates_coverage_core_profile_directory` against its languages |
| `vocabulary-gates_coverage_core_profile_tools` | check | the identifiers of the crate `gates_coverage_core_profile_tools` against its languages |
| `vocabulary-gates_coverage_core_region` | check | the identifiers of the crate `gates_coverage_core_region` against its languages |
| `vocabulary-gates_coverage_core_report` | check | the identifiers of the crate `gates_coverage_core_report` against its languages |
| `vocabulary-gates_coverage_core_source` | check | the identifiers of the crate `gates_coverage_core_source` against its languages |
| `vocabulary-gates_coverage_core_span` | check | the identifiers of the crate `gates_coverage_core_span` against its languages |
| `vocabulary-gates_coverage_core_test_boundaries` | check | the identifiers of the crate `gates_coverage_core_test_boundaries` against its languages |
| `vocabulary-gates_coverage_core_test_build` | check | the identifiers of the crate `gates_coverage_core_test_build` against its languages |
| `vocabulary-gates_vocabulary_gate` | check | the identifiers of the crate `gates_vocabulary_gate` against its languages |
| `vocabulary-gates_vocabulary_language_adapter_command_line` | check | the identifiers of the crate `gates_vocabulary_language_adapter_command_line` against its languages |
| `vocabulary-gates_vocabulary_language_adapter_file_system` | check | the identifiers of the crate `gates_vocabulary_language_adapter_file_system` against its languages |
| `vocabulary-gates_vocabulary_language_adapter_syntax` | check | the identifiers of the crate `gates_vocabulary_language_adapter_syntax` against its languages |
| `vocabulary-gates_vocabulary_language_adapter_toms_obvious_minimal_language` | check | the identifiers of the crate `gates_vocabulary_language_adapter_toms_obvious_minimal_language` against its languages |
| `vocabulary-gates_vocabulary_language_application` | check | the identifiers of the crate `gates_vocabulary_language_application` against its languages |
| `vocabulary-gates_vocabulary_language_core_books` | check | the identifiers of the crate `gates_vocabulary_language_core_books` against its languages |
| `vocabulary-gates_vocabulary_language_core_dependencies` | check | the identifiers of the crate `gates_vocabulary_language_core_dependencies` against its languages |
| `vocabulary-gates_vocabulary_language_core_foreign_name` | check | the identifiers of the crate `gates_vocabulary_language_core_foreign_name` against its languages |
| `vocabulary-gates_vocabulary_language_core_language` | check | the identifiers of the crate `gates_vocabulary_language_core_language` against its languages |
| `vocabulary-gates_vocabulary_language_core_languages` | check | the identifiers of the crate `gates_vocabulary_language_core_languages` against its languages |
| `vocabulary-stack_domain_driven_design_adapter_repository_memory` | check | the identifiers of the crate `stack_domain_driven_design_adapter_repository_memory` against its languages |
| `vocabulary-stack_domain_driven_design_core` | check | the identifiers of the crate `stack_domain_driven_design_core` against its languages |
| `coverage-gates_coverage_adapter_file_system` | check | the regions of the crate `gates_coverage_adapter_file_system` no test reaches |
| `coverage-gates_coverage_adapter_java_script_object_notation` | check | the regions of the crate `gates_coverage_adapter_java_script_object_notation` no test reaches |
| `coverage-gates_coverage_adapter_process` | check | the regions of the crate `gates_coverage_adapter_process` no test reaches |
| `coverage-gates_coverage_adapter_syntax` | check | the regions of the crate `gates_coverage_adapter_syntax` no test reaches |
| `coverage-gates_coverage_application` | check | the regions of the crate `gates_coverage_application` no test reaches |
| `coverage-gates_coverage_command_line` | check | the regions of the crate `gates_coverage_command_line` no test reaches |
| `coverage-gates_coverage_core_compiler` | check | the regions of the crate `gates_coverage_core_compiler` no test reaches |
| `coverage-gates_coverage_core_gaps` | check | the regions of the crate `gates_coverage_core_gaps` no test reaches |
| `coverage-gates_coverage_core_invocation` | check | the regions of the crate `gates_coverage_core_invocation` no test reaches |
| `coverage-gates_coverage_core_mapping_presence` | check | the regions of the crate `gates_coverage_core_mapping_presence` no test reaches |
| `coverage-gates_coverage_core_profile_directory` | check | the regions of the crate `gates_coverage_core_profile_directory` no test reaches |
| `coverage-gates_coverage_core_profile_tools` | check | the regions of the crate `gates_coverage_core_profile_tools` no test reaches |
| `coverage-gates_coverage_core_region` | check | the regions of the crate `gates_coverage_core_region` no test reaches |
| `coverage-gates_coverage_core_report` | check | the regions of the crate `gates_coverage_core_report` no test reaches |
| `coverage-gates_coverage_core_source` | check | the regions of the crate `gates_coverage_core_source` no test reaches |
| `coverage-gates_coverage_core_span` | check | the regions of the crate `gates_coverage_core_span` no test reaches |
| `coverage-gates_coverage_core_test_boundaries` | check | the regions of the crate `gates_coverage_core_test_boundaries` no test reaches |
| `coverage-gates_coverage_core_test_build` | check | the regions of the crate `gates_coverage_core_test_build` no test reaches |
| `coverage-gates_vocabulary_gate` | check | the regions of the crate `gates_vocabulary_gate` no test reaches |
| `coverage-gates_vocabulary_language_adapter_command_line` | check | the regions of the crate `gates_vocabulary_language_adapter_command_line` no test reaches |
| `coverage-gates_vocabulary_language_adapter_file_system` | check | the regions of the crate `gates_vocabulary_language_adapter_file_system` no test reaches |
| `coverage-gates_vocabulary_language_adapter_syntax` | check | the regions of the crate `gates_vocabulary_language_adapter_syntax` no test reaches |
| `coverage-gates_vocabulary_language_adapter_toms_obvious_minimal_language` | check | the regions of the crate `gates_vocabulary_language_adapter_toms_obvious_minimal_language` no test reaches |
| `coverage-gates_vocabulary_language_application` | check | the regions of the crate `gates_vocabulary_language_application` no test reaches |
| `coverage-gates_vocabulary_language_core_books` | check | the regions of the crate `gates_vocabulary_language_core_books` no test reaches |
| `coverage-gates_vocabulary_language_core_dependencies` | check | the regions of the crate `gates_vocabulary_language_core_dependencies` no test reaches |
| `coverage-gates_vocabulary_language_core_foreign_name` | check | the regions of the crate `gates_vocabulary_language_core_foreign_name` no test reaches |
| `coverage-gates_vocabulary_language_core_language` | check | the regions of the crate `gates_vocabulary_language_core_language` no test reaches |
| `coverage-gates_vocabulary_language_core_languages` | check | the regions of the crate `gates_vocabulary_language_core_languages` no test reaches |
| `coverage-stack_domain_driven_design_adapter_repository_memory` | check | the regions of the crate `stack_domain_driven_design_adapter_repository_memory` no test reaches |
| `coverage-stack_domain_driven_design_core` | check | the regions of the crate `stack_domain_driven_design_core` no test reaches |
| `compilation-web_assembly-stack_domain_driven_design_core` | check | the crate `stack_domain_driven_design_core`, compiled for WebAssembly without the standard library |
| `commit_gate` | package | the hook `commit-msg` |
| `coverage` | package | the program `tool_coverage` |
| `vocabulary` | package | the program `tool_vocabulary` |
| `default` | shell | the dev shell `harbor` |
| `formatter` | formatter | the formatter of `nix fmt` |

Every crate adds three rows of its own: `<crate>` (the crate, built and tested), `vocabulary-<crate>`
(its identifiers against its vocabulary) and `coverage-<crate>` (the regions its tests reach). A
crate tagged `nostd` adds a fourth, `compilation-web_assembly-<crate>`.
