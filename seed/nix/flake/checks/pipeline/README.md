# pipeline

The check `pipeline`. It refuses a check of the flake no task of moon builds, a task that names a
check the flake does not have, a task of the root `moon.yml` that is not in its `ci`, and a gate
whose task neither lists nor depends on a path the gate reads in `nix/flake/checks/default.nix`,
because moon would then answer from a cache that never saw the change. The root `moon.yml` lists
only paths of the root; a path under `crates` is covered by a dependency on a task of `#crate` or of
a project under `crates`, and a path under `packages` by a dependency on a task of any project
outside `crates`, since every project declares its own inputs. A gate that takes its source
from a filter instead of a list of paths is not among the sources it compares.

The tasks of `.moon/tasks/crate.yml` count once for every project tagged `crate`, the project that
inherits them, so a project without a crate, such as `server_application`, builds no check of a
crate.
