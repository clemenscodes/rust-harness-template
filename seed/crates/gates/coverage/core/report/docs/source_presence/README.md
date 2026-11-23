# The source presence

The module `source_presence` contains `SourcePresence`, which tells from a report and a test build
whether the report contains a region of a source under the source directory of the test build, the
directory `src` beside its manifest. A path counts where it is under that directory component by
component, so `src_old` beside `src` is no part of it.

The measurement hands `llvm-cov export` the source directory of the crate it measures. Where no
source there contains a region, `llvm-cov` exports every file the tests reach instead, the sources of
the crates the crate depends on and of the registry among them. Such an export is the absence of
the sources, and the measurement writes the empty export in its place, so the gate never judges a
region of another crate. Every other export contains only the sources of the crate and is their
presence.
