# ffi_demo

Rust and C calling each other, used in notebook 07.

| File | Holds |
| --- | --- |
| `csrc/revcomp.c` | a C function that reverse-complements DNA |
| `build.rs` | compiles the C file with the `cc` crate before the Rust code builds |
| `src/lib.rs` | `reverse_complement`, a safe Rust wrapper around the C function, and `seq_gc_content`, a Rust function exported for C |
| `include/seqffi.h` | the C declaration of the exported function |
| `c_caller/main.c` | a C program that calls the Rust library |
| `tests/ffi.rs` | tests for both directions |

## Rust calling C

```bash
cargo test
```

## C calling Rust (Linux or WSL; on macOS the library is `libffi_demo.dylib`)

```bash
cargo build --release
gcc c_caller/main.c -Iinclude -Ltarget/release -lffi_demo -o target/gc_demo
LD_LIBRARY_PATH=target/release ./target/gc_demo
```

```text
C says: GC("ATGCGC") = 0.667
C says: GC("ATATAT") = 0.000
C says: GC("GGGG") = 1.000
C says: GC("") = -1.000
C says: GC(NULL) = -1.000
```
