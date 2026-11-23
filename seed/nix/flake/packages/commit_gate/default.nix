{
  coreutils,
  gawk,
  git,
  gnugrep,
  writeShellApplication,
}:
writeShellApplication {
  name = "commit_gate";
  runtimeInputs = [
    coreutils
    gawk
    git
    gnugrep
  ];
  text = ''
    message_file="$1"
    refused_forms="${../../checks/word/refused_forms.txt}"
    pattern='^(build|chore|ci|docs|feat|fix|perf|refactor|revert|style|test)(\([a-z0-9_-]+\))?!?: [^ ].*$'
    message="$(git stripspace --strip-comments < "$message_file")"
    subject="$(head --lines=1 <<<"$message")"
    refusal=0
    if ! grep --quiet --extended-regexp "$pattern" <<<"$subject"; then
      echo "[COMMIT] the subject is not a conventional commit: $subject"
      refusal=1
    fi
    trailers="$(git interpret-trailers --parse <<<"$message")"
    if [ -n "$trailers" ]; then
      echo "[COMMIT] the message must not contain a trailer, but has: $trailers"
      refusal=1
    fi
    message_words="$(awk '{ text = gensub(/([a-z0-9])([A-Z])/, "\\1 \\2", "g", $0); text = gensub(/([A-Z]+)([A-Z][a-z])/, "\\1 \\2", "g", text); print tolower(text) }' <<<"$message" | tr --complement --squeeze-repeats '[:lower:]' '\n')"
    if refused_matches="$(grep --line-regexp --fixed-strings --file=<(tr ' ' '\n' < "$refused_forms") <<<"$message_words")"; then
      refused_words="$(sort --unique <<<"$refused_matches" | tr '\n' ' ')"
      echo "[COMMIT] the message contains words that are wrong in every technical text: $refused_words"
      refusal=1
    else
      grep_status="$?"
      if [ "$grep_status" -ne 1 ]; then
        echo "[COMMIT] the list of refused words $refused_forms cannot be read."
        exit "$grep_status"
      fi
    fi
    exit "$refusal"
  '';
}
