function report_finding(position, message) {
  crate_name = source_path
  sub(/\/src\/.*/, "", crate_name)
  crate_counts[crate_name] += 1
  printf "[ERROR] %s:%s: %s\n", source_path, token_line[position], message
  finding_count += 1
}
function read_source_line(line_number) {
  if (!(source_path in source_read)) {
    source_read[source_path] = 1
    delete source_text
    source_line_count = 0
    while ((getline source_line < source_path) > 0) {
      source_line_count += 1
      source_text[source_line_count] = source_line
    }
    close(source_path)
  }
  return source_text[line_number]
}
function test_error_name(name) {
  return name == "error" || name ~ /_error$/ || (name in error_bindings)
}
function test_text_name(name) {
  return name == "error_text" || name == "description" || name == "message" || name == "error_message" || name == "reason" || name == "reason_text" || name ~ /_description$/
}
function test_opaque_type(type_text) {
  return type_text ~ /(^| )(Box|Arc|Rc) < dyn ([A-Za-z_]+ : : )*[A-Za-z_]*Error/ || type_text ~ /(^| )(anyhow|eyre)( |$)/
}
function record_use(path_text, alias_name, position,    segment_list, segment_count, name) {
  if (path_text ~ /^(crate|self|(super::)*super)(::error)?::Error$/) {
    report_finding(position, "`use " path_text "` names an error that belongs to no concept. Use the error of the concept that fails.")
  }
  segment_count = split(path_text, segment_list, "::")
  if (segment_list[segment_count] == "self") {
    sub(/::self$/, "", path_text)
    segment_count -= 1
  }
  if (segment_count == 0 || segment_list[segment_count] == "*") {
    return
  }
  name = (alias_name != "") ? alias_name : segment_list[segment_count]
  use_paths[name] = path_text
}
function read_use(position,    text, depth, prefix_stack, current_path, alias_name) {
  depth = 0
  prefix_stack[0] = ""
  current_path = ""
  alias_name = ""
  for (position += 1; position <= token_count; position++) {
    text = token_text[position]
    if (text == ":") {
      continue
    } else if (text == "as") {
      position += 1
      alias_name = token_text[position]
    } else if (text == "{") {
      depth += 1
      prefix_stack[depth] = current_path
      current_path = ""
    } else if (text == "," || text == "}" || text == ";") {
      if (current_path != "") {
        record_use((prefix_stack[depth] == "") ? current_path : prefix_stack[depth] "::" current_path, alias_name, position)
      }
      current_path = ""
      alias_name = ""
      if (text == "}") {
        depth -= 1
      } else if (text == ";") {
        return position
      }
    } else {
      current_path = (current_path == "") ? text : current_path "::" text
    }
  }
  return position
}
function resolve_path(path_text,    first_name, rest_text, seen_names, resolution_text) {
  resolution_text = path_text
  while (1) {
    first_name = resolution_text
    sub(/::.*/, "", first_name)
    rest_text = substr(resolution_text, length(first_name) + 1)
    if (first_name == "crate" && source_path ~ /^\.\/crates\/stack\/domain_driven_design\/core\//) {
      return "stack_domain_driven_design_core" rest_text
    }
    if (!(first_name in use_paths) || (first_name in seen_names)) {
      return resolution_text
    }
    seen_names[first_name] = 1
    resolution_text = use_paths[first_name] rest_text
  }
}
function test_erased_type(type_text,    path_list, path_count, path_index) {
  gsub(/ : : /, "::", type_text)
  path_count = split(type_text, path_list, " ")
  for (path_index = 1; path_index <= path_count; path_index++) {
    if (path_list[path_index] ~ /^[A-Za-z_][A-Za-z0-9_:]*$/ && resolve_path(path_list[path_index]) == "stack_domain_driven_design_core::adapter::error::Error") {
      return 1
    }
  }
  return 0
}
function skip_attribute(position,    depth) {
  while (token_text[position] == "#" && token_text[position + 1] == "[") {
    depth = 0
    for (position += 1; position <= token_count; position++) {
      if (token_text[position] == "[") {
        depth += 1
      } else if (token_text[position] == "]") {
        depth -= 1
        if (depth == 0) {
          break
        }
      }
    }
    position += 1
  }
  return position
}
function finish_slot() {
  if (slot_open && test_erased_type(slot_type)) {
    report_finding(slot_position, "the " slot_label " in `" type_name "` is the erased error of `stack_domain_driven_design_core::adapter::error`. Every port declares its own concrete error, and the error that wraps it names that type.")
  }
  if (!type_error) {
    slot_open = 0
    return
  }
  if (slot_open && slot_name != "" && test_text_name(slot_name)) {
    report_finding(slot_position, "the field `" slot_name "` in the error `" type_name "` is a fault written out as a text. An error names the measured values and the error of the port it wraps, and only its Display writes a text.")
  }
  if (slot_open && test_opaque_type(slot_type)) {
    gsub(/ : : /, "::", slot_type)
    gsub(/ < /, "<", slot_type)
    gsub(/ >/, ">", slot_type)
    gsub(/ , /, ", ", slot_type)
    report_finding(slot_position, "the " slot_label " in the error `" type_name "` is the opaque error `" slot_type "`. Every port declares its own concrete error, and the error that wraps it names that type.")
  }
  slot_open = 0
}
function start_slot(position, name, label) {
  finish_slot()
  slot_open = 1
  slot_position = position
  slot_name = name
  slot_label = label
  slot_type = ""
}
function read_type(position, is_enumeration,    depth, text, previous_text, following_text, bracket, slot_depth, variant_name, tuple_index) {
  position += 2
  depth = 0
  for (; position <= token_count; position++) {
    text = token_text[position]
    if (text == "<") {
      depth += 1
    } else if (text == ">" && token_text[position - 1] != "-") {
      depth -= 1
    } else if (depth == 0 && (text == "{" || text == "(" || text == ";")) {
      break
    }
  }
  if (token_text[position] == ";") {
    return position
  }
  depth = 0
  slot_open = 0
  slot_depth = -1
  variant_name = type_name
  for (; position <= token_count; position++) {
    position = skip_attribute(position)
    text = token_text[position]
    previous_text = token_text[position - 1]
    following_text = token_text[position + 1]
    if (text == "{" || text == "(" || text == "[" || (text == "<" && slot_open)) {
      depth += 1
      bracket[depth] = text
      if (text == "(" && ((depth == 1 && !is_enumeration) || (depth == 2 && is_enumeration))) {
        tuple_index = 0
        slot_depth = depth
        start_slot(position, "", "field at index 0 of `" variant_name "`")
        continue
      }
    } else if (text == "}" || text == ")" || text == "]" || (text == ">" && slot_open && previous_text != "-")) {
      if (depth == slot_depth) {
        finish_slot()
        slot_depth = -1
      }
      depth -= 1
      if (depth == 0) {
        return position
      }
    } else if (text == "," && depth == slot_depth) {
      finish_slot()
      if (bracket[depth] == "(") {
        tuple_index += 1
        start_slot(position, "", "field at index " tuple_index " of `" variant_name "`")
      }
      slot_depth = (bracket[depth] == "(") ? depth : -1
      continue
    } else if (bracket[depth] == "{" && following_text == ":" && token_text[position + 2] != ":" && text ~ /^[a-z_][a-z0-9_]*$/ && (previous_text == "{" || previous_text == "," || previous_text == "pub" || previous_text == ")" || previous_text == "]")) {
      slot_depth = depth
      start_slot(position, text, "field `" text "`")
      position += 1
      continue
    } else if (is_enumeration && depth == 1 && text ~ /^[A-Z]/ && (previous_text == "{" || previous_text == "," || previous_text == "]")) {
      variant_name = text
    }
    if (slot_open && depth >= slot_depth) {
      slot_type = (slot_type == "") ? text : slot_type " " text
    }
  }
  return position
}
function read_format(position,    depth, text, line_number, line_text, capture) {
  depth = 0
  format_error_name = ""
  for (; position <= token_count; position++) {
    text = token_text[position]
    if (text == "(" || text == "[" || text == "{") {
      depth += 1
    } else if (text == ")" || text == "]" || text == "}") {
      depth -= 1
      if (depth == 0) {
        break
      }
    } else if (depth > 0 && token_kind[position] != "punctuation" && test_error_name(text) && token_text[position + 1] != "." && token_text[position - 1] != "." && format_error_name == "") {
      format_error_name = text
    }
  }
  for (line_number = token_line[format_position]; line_number <= token_line[position]; line_number++) {
    line_text = read_source_line(line_number)
    while (match(line_text, /\{[a-z_][a-z0-9_]*(:[^}]*)?\}/)) {
      capture = substr(line_text, RSTART + 1, RLENGTH - 2)
      sub(/:.*/, "", capture)
      line_text = substr(line_text, RSTART + RLENGTH)
      if (test_error_name(capture) && format_error_name == "") {
        format_error_name = capture
      }
    }
  }
  return position
}
function read_functions(    position, text, function_stack, depth_stack, stack_size, pending_function, function_count, brace_depth, parenthesis_depth, pending_parenthesis_depth) {
  delete function_of
  delete function_display
  brace_depth = 0
  parenthesis_depth = 0
  stack_size = 0
  pending_function = 0
  function_count = 0
  for (position = 1; position <= token_count; position++) {
    text = token_text[position]
    if (text == "fn" && token_kind[position] == "identifier") {
      function_count += 1
      pending_function = function_count
      pending_parenthesis_depth = parenthesis_depth
    } else if (pending_function && text == "Formatter") {
      function_display[pending_function] = 1
    } else if (text == "(") {
      parenthesis_depth += 1
    } else if (text == ")") {
      parenthesis_depth -= 1
    } else if (text == ";" && pending_function && parenthesis_depth == pending_parenthesis_depth) {
      pending_function = 0
    } else if (text == "{") {
      brace_depth += 1
      if (pending_function && parenthesis_depth == pending_parenthesis_depth) {
        stack_size += 1
        function_stack[stack_size] = pending_function
        depth_stack[stack_size] = brace_depth
        pending_function = 0
      }
    } else if (text == "}") {
      if (stack_size > 0 && depth_stack[stack_size] == brace_depth) {
        stack_size -= 1
      }
      brace_depth -= 1
    }
    function_of[position] = (stack_size > 0) ? function_stack[stack_size] : 0
  }
}
function test_flattening(position) {
  return !function_display[function_of[position]]
}
function test_position_sink(position,    opening_position, nesting, text, previous_text) {
  previous_text = token_text[position - 1]
  if (previous_text == ":" && token_text[position - 2] != ":" && token_text[position - 2] ~ /^[a-z_][a-z0-9_]*$/) {
    return token_text[position - 2] != "foreign_message"
  }
  nesting = 0
  for (opening_position = position - 1; opening_position > 0; opening_position--) {
    text = token_text[opening_position]
    if (text == ")" || text == "]" || text == "}") {
      nesting += 1
    } else if (text == "(" || text == "[" || text == "{") {
      if (nesting > 0) {
        nesting -= 1
        continue
      }
      if (text == "(") {
        return token_text[opening_position - 1] ~ /^([A-Z][A-Za-z0-9_]*|map_err|ok_or|ok_or_else)$/
      }
      if (text == "{" && (previous_text == "{" || previous_text == ",") && (token_text[position + 1] == "}" || token_text[position + 1] == ",")) {
        return token_text[position] != "foreign_message" && token_text[opening_position - 1] ~ /^[A-Z][A-Za-z0-9_]*$/
      }
      return 0
    } else if (nesting == 0 && (text == ";" || text == "=>")) {
      return 0
    }
  }
  return 0
}
function test_text_sink(start_position, end_position,    binding_name, use_position, function_number) {
  if (test_position_sink(start_position)) {
    return 1
  }
  if (token_text[start_position - 1] != "=" || token_text[start_position - 3] != "let" || token_text[end_position + 1] != ";") {
    return 0
  }
  binding_name = token_text[start_position - 2]
  function_number = function_of[start_position]
  for (use_position = end_position + 1; use_position <= token_count && function_of[use_position] == function_number; use_position++) {
    if (token_text[use_position] == binding_name && token_text[use_position - 1] != "." && test_position_sink(use_position)) {
      return 1
    }
  }
  return 0
}
function read_implementation_header(position,    depth, text, trait_flag) {
  depth = 0
  trait_flag = 0
  for (position += 1; position <= token_count; position++) {
    text = token_text[position]
    if (text == "<" || text == "(" || text == "[") {
      depth += 1
    } else if ((text == ">" && token_text[position - 1] != "-") || text == ")" || text == "]") {
      depth -= 1
    } else if (depth == 0 && text == "for") {
      trait_flag = 1
    } else if (depth == 0 && (text == "{" || text == ";")) {
      implementation_trait[position] = trait_flag
      return
    }
  }
}
function read_source(    position, text, error_module_depth, brace_depth, implementation_depth, implementation_flag, implementation_size) {
  delete error_bindings
  delete use_paths
  error_module_depth = (source_path ~ /\/src\/(.*\/)?error(\/|\.rs$)/) ? -1 : 0
  read_functions()
  brace_depth = 0
  for (position = 1; position <= token_count; position++) {
    text = token_text[position]
    if (text == "Err" && token_text[position + 1] == "(" && token_text[position + 3] == ")" && token_text[position + 2] ~ /^[a-z][a-z0-9_]*$/) {
      error_bindings[token_text[position + 2]] = 1
    }
    if (text == "map_err" && token_text[position + 1] == "(" && token_text[position + 2] == "|" && token_text[position + 4] == "|" && token_text[position + 3] ~ /^[a-z][a-z0-9_]*$/) {
      error_bindings[token_text[position + 3]] = 1
    }
    if (text == "use" && token_kind[position] == "identifier" && token_text[position + 1] != "<") {
      position = read_use(position)
      continue
    }
    if (text == "map_err" && token_text[position + 1] == "(" && token_text[position + 2] == "ToString" && token_text[position + 5] == "to_string") {
      report_finding(position, "`map_err` turns an error into a text with `ToString::to_string`. Wrap the error in the error of this concept instead.")
    }
  }
  delete implementation_trait
  implementation_size = 0
  for (position = 1; position <= token_count; position++) {
    text = token_text[position]
    if (text == "impl" && token_kind[position] == "identifier" && token_text[position - 1] != "->" && token_text[position - 1] != ">" && token_text[position - 1] != "(" && token_text[position - 1] != ":" && token_text[position - 1] != "&" && token_text[position - 1] != "<" && token_text[position - 1] != ",") {
      read_implementation_header(position)
    }
    if (text == "{") {
      brace_depth += 1
      if (position in implementation_trait) {
        implementation_size += 1
        implementation_depth[implementation_size] = brace_depth
        implementation_flag[implementation_size] = implementation_trait[position]
      }
    } else if (text == "}") {
      if (brace_depth == error_module_depth) {
        error_module_depth = 0
      }
      if (implementation_size > 0 && implementation_depth[implementation_size] == brace_depth) {
        implementation_size -= 1
      }
      brace_depth -= 1
    } else if (text == "use" && token_kind[position] == "identifier" && token_text[position + 1] != "<") {
      while (position <= token_count && token_text[position] != ";") {
        position += 1
      }
    } else if (text == "crate" && token_text[position + 1] == ":" && token_text[position + 3] == "Error" && token_text[position - 1] != ":") {
      report_finding(position, "`crate::Error` names a crate-wide error. Use the error of the concept that fails.")
    } else if (text == "crate" && token_text[position + 1] == ":" && token_text[position + 3] == "error" && token_text[position + 6] == "Error" && token_text[position - 1] != ":") {
      report_finding(position, "`crate::error::Error` names a crate-wide error. Use the error of the concept that fails.")
    } else if (text == "trait" && token_kind[position] == "identifier" && token_text[position + 1] == "Error") {
      report_finding(position, "the type `Error` belongs to no concept. Name it for the concept that fails, as docs/STYLE.md states.")
    } else if (text == "type" && token_kind[position] == "identifier" && token_text[position + 1] == "Error" && (token_text[position + 2] != "=" || !(implementation_size > 0 && implementation_flag[implementation_size]))) {
      report_finding(position, "the type `Error` belongs to no concept. Name it for the concept that fails, as docs/STYLE.md states.")
    } else if (text == "mod" && token_text[position + 1] == "error" && token_text[position + 2] == "{" && error_module_depth == 0) {
      error_module_depth = brace_depth + 1
    } else if ((text == "struct" || text == "enum") && token_kind[position] == "identifier" && token_kind[position + 1] == "declaration") {
      type_name = token_text[position + 1]
      type_error = (type_name == "Error" || type_name ~ /Error$/ || error_module_depth != 0)
      if (type_name == "Error") {
        report_finding(position, "the type `Error` belongs to no concept. Name it for the concept that fails, as docs/STYLE.md states.")
      }
      position = read_type(position, text == "enum")
      continue
    } else if (text == "to_string" && token_text[position - 1] == "." && token_text[position + 1] == "(" && test_error_name(token_text[position - 2]) && test_flattening(position) && test_text_sink(position - 2, position + 2)) {
      report_finding(position, "`" token_text[position - 2] ".to_string()` turns the error `" token_text[position - 2] "` into a text that goes into a field or a variant. Make the error the source of the error that wraps it instead.")
    } else if (text == "Error" && token_text[position + 1] == ":" && token_text[position + 3] ~ /^(other|new)$/ && (token_text[position + 4] == "(" || token_text[position + 4] == ")") && test_flattening(position) && resolve_path((token_text[position - 1] == ":" ? token_text[position - 3] "::" : "") "Error") ~ /^(std::)?io::Error$/) {
      report_finding(position, "`io::Error::" token_text[position + 3] "` makes an io::Error out of a text. Name the fault in the error of this concept, with its measured values.")
    } else if (text == "format" && token_text[position + 1] == "!" && test_flattening(position)) {
      format_position = position
      format_end = read_format(position + 2)
      if (format_error_name != "" && test_text_sink(format_position, format_end)) {
        report_finding(format_position, "`format!` writes the error `" format_error_name "` into a text that goes into a field or a variant. Make the error the source of the error that wraps it instead.")
      }
    }
  }
}
{
  if ($1 != source_path && token_count > 0) {
    read_source()
    token_count = 0
    delete token_text
    delete token_kind
    delete token_line
  }
  source_path = $1
  token_count += 1
  token_line[token_count] = $2
  token_kind[token_count] = $4
  token_text[token_count] = $5
}
END {
  if (token_count > 0) {
    read_source()
  }
  if (finding_count > 0) {
    PROCINFO["sorted_in"] = "@ind_str_asc"
    for (crate_name in crate_counts) {
      printf "[ERROR] %5d %s\n", crate_counts[crate_name], crate_name
    }
    printf "[ERROR] %d findings break the rules of errors of docs/STYLE.md (owner, 2026-12-25): every concept owns its error, and an error wraps the concrete error of a port as a typed field, never as a text.\n", finding_count
    exit 1
  }
}
