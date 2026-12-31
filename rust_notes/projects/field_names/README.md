# field_names

A procedural derive macro used in notebook 05. `#[derive(FieldNames)]` on a struct adds two methods:

```rust
#[derive(FieldNames)]
struct Sample { id: String, tissue: &'static str, reads: u64 }

Sample::field_names()   // ["id", "tissue", "reads"]
sample.describe()       // Sample { id = "S1", tissue = "tumour", reads = 1200000 }
```

Procedural macros must live in their own crate with `proc-macro = true` in `Cargo.toml`.
`src/lib.rs` parses the struct with `syn` and generates code with `quote`.

```bash
cargo test        # builds the macro and runs tests/derive.rs, which uses it
```
