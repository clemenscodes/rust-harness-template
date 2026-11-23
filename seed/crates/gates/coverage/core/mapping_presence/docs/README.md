{{#include ../README.md}}

## The concept

`MappingPresence` reads from the section headers `llvm-objdump` lists whether one of the executables has `__llvm_covmap` or, in COFF, `.lcovmap`. Where none does, the tests contain no region, and the measurement writes the empty export.
