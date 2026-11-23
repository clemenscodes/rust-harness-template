# word

The check `word`. It reads every file of the tree, with no exception: the sources, their tests,
their strings and their comments, the documents, the manifests, the Nix and the shell. The commit
gate `nix/flake/packages/commit_gate` reads every commit message the same way.

Some words are wrong in every technical text. `refused_forms.txt` beside this file lists every form
of them, and it is the one file of the tree that spells them. No text and no name of any file may
contain one, and a list that is missing or empty is refused as well.

Every other rule below applies to names alone, and to every name: the names of Rust are the
declarations `tool_vocabulary --text-tokens` prints for the whole source, the tests and the names of
their functions included, but nothing the code only uses, such as `size_of` of the standard library.
An item of an `impl` of a trait, `fn main` and `const fn new` keep the names the trait, Rust and
`docs/STYLE.md` declare. Beside them it reads the package name of every manifest, the bindings and the
arguments of Nix, and the variables and the functions of a shell script and of the shell inside a
string of Nix, where only the name of an assignment, of a `for` and of a function is read.

A name falls apart at its underscores, its hyphens and its capitals into words, so `ReadingSlot` is
`reading` and `slot`.

- In any name no word may be a form of `say`, `speak`, `tell`, `ask` and `aim`, or `nought`,
  `place`, `whole`, `reading`, `written`, `given`, `at`, `of`, `over`, `wrote`, `number`, `found`,
  `one`, `other`, `later`, `behind` and `rest`.
- No word may be a form of `refuse` or `refusal`, in the crates under `crates/gates`,
  under `nix/flake/checks`, in `commit_gate` and in the hooks excepted, because a gate
  really refuses.
- No name calls a thing a run, such as `first_run` or `run_of`.
- A function begins, after `try_`, with none of `get`, `make`, `build`, `run`, `do`, `handle`,
  `process`, `execute`, `apply`, `perform`, `take`, `find`, `collect` and `print`, is no
  `new` and no `with_`, and is none of `first`, `last`, `end` and `inside` alone.
- A module is none of `util`, `utils`, `helper`, `helpers`, `common`, `misc`, `shared`, `strip`,
  `parse`, `unpack`, `load` and `sync`. Inside a test module, after `#[cfg(test)]`, `helper` is the
  submodule `docs/STYLE.md` prescribes for what only tests need, and the gate admits it.
- A value or a constant is alone none of the acts and participles of `docs/STYLE.md`, such as
  `taken`, `kept`, `done` and `own`, none of the stopgaps above, none of `first`, `last`, `start`,
  `end` and `inside`, and no number such as `four`, and its last word is no past tense and no
  gerund, the nouns of the gate such as `setting` excepted.

