# genome_tools

A small production-style Cargo **workspace**, used in notebook 10.

```text
genome_tools/
├── Cargo.toml              # [workspace]: members, shared versions and dependencies, release profiles
├── crates/
│   ├── kmer-core/          # library: k-mer counting two ways, tests, criterion benchmark
│   └── kmer-cli/           # binary `kmers`: clap arguments, anyhow errors, tracing logs
├── Dockerfile              # multi-stage image with only the binary, running as a non-root user
├── deny.toml               # cargo-deny: advisories, licences, banned crates
└── ci/rust.yml             # GitHub Actions: fmt, clippy, tests, release build, cargo-deny
```

```bash
cargo test --workspace                          # 3 tests
cargo run --release -p kmer-cli -- ../seqstats/tests/data/sample.fasta -k 3 -t 5
RUST_LOG=debug cargo run -p kmer-cli -- ../seqstats/tests/data/sample.fasta
cargo bench -p kmer-core --bench kmers          # naive String keys vs packed u64 keys
docker build -t kmers . && docker run --rm -v "$PWD:/data" kmers /data/some.fasta
```

The Dockerfile was not built while writing these notes (no Docker daemon was available); everything
else here was run.
