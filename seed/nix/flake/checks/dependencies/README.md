# dependencies

The check `dependencies`. It refuses a member of the workspace that is no crate of the tree and a
crate that is no member, a crate without a `moon.yml`, and a `dependsOn` of a `moon.yml` that does
not name exactly the crates the `Cargo.toml` of the crate names by path: each production
dependency with the scope `production`, and each development dependency that is no production
dependency with the scope `development`.

`dependsOn` is the only place a crate declares what it depends on. moon reads the graph of the
projects from it, so the constraints of `.moon/workspace.yml` judge every edge, and the task
`sources` of `.moon/tasks/crate.yml` carries the hash of every crate a crate reaches, directly or
through others, into the hash of its gates.
