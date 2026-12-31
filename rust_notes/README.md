# Rust notes: from first program to production, with bioinformatics examples

Wafula Juma · December 2026

Interactive notes that follow an eleven-phase Rust developer roadmap. Each phase is a Jupyter notebook
that runs Rust code cell by cell, so you can read an idea, run it, change it and run it again. The
examples use DNA, genes, proteins and variants, like the other notes in this repository.

Every notebook was run from top to bottom before it was committed, and the output of that run is saved
in the file. Timings in notebook 10 will differ on your machine; everything else should match. GitHub shows it, so you can read the notes and see what each cell prints without installing
anything.

## The notebooks

| Notebook | Roadmap phase | Covers |
| --- | --- | --- |
| [`01_rust_fundamentals.ipynb`](notebooks/01_rust_fundamentals.ipynb) | 1 · Rust fundamentals | installing Rust, Cargo and the toolchain, a first program, variables and mutability, data types and operators, functions, control flow, loops, pattern matching, comments and modules |
| [`02_ownership_and_memory.ipynb`](notebooks/02_ownership_and_memory.ipynb) | 2 · Ownership and memory management | ownership rules, moves, `Copy` and `Clone`, scope and `Drop`, borrowing, `&` and `&mut`, lifetimes, the borrow checker, stack and heap, `Box`, `Rc`, `RefCell`, `Weak`, RAII |
| [`03_data_structures.ipynb`](notebooks/03_data_structures.ipynb) | 3 · Data structures | `Vec`, `String` and `&str`, `HashMap`, `BTreeMap`, `HashSet`, tuples and arrays, structs, enums, traits, generics, a linked list, trees, graphs with BFS and DFS, `BinaryHeap` with top-k and Dijkstra, a custom collection |
| [`04_error_handling_and_testing.ipynb`](notebooks/04_error_handling_and_testing.ipynb) | 4 · Error handling and testing | `Option` and `Result`, combinators, panics, the `?` operator, custom error types, `thiserror` and `anyhow`; unit, integration and doc tests on a real crate ([`projects/seqstats`](projects/seqstats)); test-driven development |
| [`05_advanced_rust.ipynb`](notebooks/05_advanced_rust.ipynb) | 5 · Advanced Rust programming | lifetimes in depth, trait bounds, supertraits and blanket impls, associated types and consts, closures, iterators, `macro_rules!`, a procedural derive macro ([`projects/field_names`](projects/field_names)), advanced patterns, functional error handling, iterator adapters, zero-cost abstractions |
| [`06_concurrency_and_async.ipynb`](notebooks/06_concurrency_and_async.ipynb) | 6 · Concurrency and async Rust | threads and scoped threads, channels and pipelines, `Arc<Mutex>`, `RwLock`, atomics, `LazyLock`, Rayon, `Send` and `Sync`, `async`/`await`, a hand-written executor, Tokio tasks, `join!`, `select!`, timeouts, and an async TCP service |
| [`07_systems_programming.ipynb`](notebooks/07_systems_programming.ipynb) | 7 · Systems programming | processes and pipes, file systems and streaming large files, system calls with `libc`, signals, Unix sockets, memory layout and niches, raw pointers, unsafe Rust and safe abstractions, FFI in both directions ([`projects/ffi_demo`](projects/ffi_demo)) |
| [`08_backend_and_apis.ipynb`](notebooks/08_backend_and_apis.ipynb) | 8 · Backend and API development | Axum routes, extractors, state and middleware; Actix Web and Rocket compared; PostgreSQL, MySQL and SQLite; SQLx, transactions and Diesel; migrations; connection pools; REST design, token authentication and roles, WebSockets and API tests, all on a working service ([`projects/variant_api`](projects/variant_api)) |
| [`09_rust_for_ai.ipynb`](notebooks/09_rust_for_ai.ipynb) | 9 · Rust for AI and machine learning | Python modules in Rust with PyO3 ([`projects/seqkit_py`](projects/seqkit_py)), the Claude API from Rust, structured output, a BPE tokenizer and decoding loop, Candle tensors and gradient descent, Linfa k-means, Burn and ONNX Runtime, tool calling, an agent loop, RAG and vector search |
| [`10_production_and_deployment.ipynb`](notebooks/10_production_and_deployment.ipynb) | 10 · Production and deployment | Cargo workspaces, a clap CLI, multi-stage Docker builds, systemd, GitHub Actions CI, Criterion benchmarks, profiling, memory and CPU optimisation with Rayon, `cargo audit` and `cargo deny`, secure coding, `tracing` logs and monitoring, production debugging ([`projects/genome_tools`](projects/genome_tools)) |
| [`11_projects.ipynb`](notebooks/11_projects.ipynb) | 11 · Real-world Rust projects | thirteen projects with a working core and extensions: FASTQ CLI, compression tool, JSON parser, password vault, REST API, thread-pool web server, URL shortener, log-structured key-value store, mini shell, consistent hashing, framed TCP service, inference engine, provenance blockchain |

Work through them in order: each one builds on the ones before it. Every notebook ends with exercises,
then a cell holding the answers.

Some topics need a real Cargo project rather than a notebook cell. Those live in [`projects/`](projects/),
each with its own README, and the notebooks load them with `:dep`:

| Project | Used in | Shows |
| --- | --- | --- |
| [`seqstats`](projects/seqstats) | notebook 04 | a library with unit tests, integration tests and doc tests (`cargo test`) |
| [`field_names`](projects/field_names) | notebook 05 | a procedural derive macro built with `syn` and `quote` |
| [`ffi_demo`](projects/ffi_demo) | notebook 07 | C code compiled into a Rust crate with `build.rs`, and a Rust library called from a C program |
| [`variant_api`](projects/variant_api) | notebook 08 | a REST and WebSocket API with Axum, SQLx, migrations, token auth and 7 API tests |
| [`seqkit_py`](projects/seqkit_py) | notebook 09 | a Python module written in Rust with PyO3 and maturin |
| [`genome_tools`](projects/genome_tools) | notebook 10 | a workspace with a library, a CLI, a Criterion benchmark, a Dockerfile, a CI workflow and `cargo-deny` settings |

## Setting up

You need three things: Rust, Jupyter, and **evcxr**, the Jupyter kernel that runs Rust.

### 1. Install Rust

Linux, macOS or WSL on Windows:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
rustc --version
```

Windows (native): run `rustup-init.exe` from [rustup.rs](https://rustup.rs) and accept the offer to
install the Visual Studio C++ Build Tools.

### 2. Install Jupyter

```bash
pip install notebook          # or: pip install jupyterlab
```

If you use Anaconda, `conda install notebook` works too.

### 3. Install the Rust kernel

```bash
cargo install --locked evcxr_jupyter     # compiles for a few minutes the first time
evcxr_jupyter --install                  # registers the "Rust" kernel with Jupyter
rustup component add rust-src            # lets the kernel offer completions
```

### 4. Open the notebooks

```bash
cd rust_notes/notebooks
jupyter notebook                         # or: jupyter lab
```

Open a notebook and check the kernel name in the top right says **Rust**. If it says Python, choose
*Kernel → Change kernel → Rust*. Press **Shift+Enter** to run a cell.

The first cell you run takes a few seconds while the kernel starts and compiles. After that each cell
compiles in about a second.

## How the notebook kernel differs from a normal Rust program

The kernel compiles each cell and keeps your variables, functions and types alive between cells.
A few differences follow from that, and the notebooks point them out where they come up:

- **Top-level code.** You can write `let` statements, loops and `println!` at the top level of a cell.
  In a Cargo project they would go inside `fn main()`.
- **Showing a value.** A cell whose last line has no semicolon prints that value with `{:?}`.
- **References inside `{ }`.** The kernel cannot keep a reference in a top-level variable from one cell
  to the next, so cells that borrow are wrapped in `{ }`. You would not need the braces inside `main`.
- **Closures.** For the same reason, a closure stored in a top-level variable is written as a small
  `fn` instead.
- **Crates.** `:dep rand = "0.9"` in a cell adds a crate, like `cargo add rand` in a project. Notebooks that
  use crates add them all in a setup cell at the top, and the first run downloads and compiles them.
- **Start Jupyter from the `notebooks` folder.** Notebooks 04, 05, 07, 08 and 10 load projects by relative
  path (`../projects/...`).
- **Language-model examples run offline.** Notebook 09 uses the official `anthropic` crate with its mock
  HTTP client, so it needs no API key and costs nothing; it also shows the change that calls the real API.
- **Projects that need more than a notebook.** Cargo workspaces, integration tests, procedural macros,
  web servers and FFI need real project files. Those notebooks explain the idea in cells and give the
  files and commands to build the project yourself.

## Versions

Run with Rust 1.100.1 and evcxr_jupyter 0.23.0 (December 2026). The examples use the 2024 edition and
only the standard library unless a notebook says otherwise.
