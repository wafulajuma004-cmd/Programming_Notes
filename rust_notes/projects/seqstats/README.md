# seqstats

A small library used in notebook 04 to show the three kinds of Rust test side by side.

| File | Holds |
| --- | --- |
| `src/lib.rs` | FASTA parsing, GC content and translation, a custom error type, doc tests in the `///` comments, and unit tests in `mod tests` |
| `tests/integration.rs` | integration tests that use only the public API |
| `tests/data/sample.fasta` | the test data: fragments of BRCA1 and TP53 |

```bash
cargo test                  # 9 unit tests (1 ignored), 3 integration tests, 4 doc tests
cargo test -- --ignored     # the slow test
cargo doc --open            # the documentation, with the examples rendered
```
