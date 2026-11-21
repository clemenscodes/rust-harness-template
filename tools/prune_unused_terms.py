import re, sys, collections
report, root = sys.argv[1], sys.argv[2]
unused = collections.defaultdict(set)
for line in open(report):
    m = re.match(r'\[LANGUAGE\] `crates/([^`]*)` defines the term `([^`]*)`, but no package name', line)
    if m:
        unused[m.group(1)].add(m.group(2))
block = re.compile(r'        \{\n            let spelling: &\[&str\] = &\[(.*?)\];\n.*?TermText::new\(spelling, definition\)\n        \},\n', re.S)
for directory, terms in unused.items():
    path = f"{root}/crates/gates/vocabulary/gate/src/domain/contexts/{directory}/mod.rs"
    text = open(path).read()
    removed = set()
    def keep(m):
        words = re.findall(r'"([^"]*)"', m.group(1))
        term = " ".join(words)
        if term in terms:
            removed.add(term)
            return ""
        return m.group(0)
    text = block.sub(keep, text)
    open(path, "w").write(text)
    print(directory, len(terms), len(removed), sorted(terms - removed)[:10])
