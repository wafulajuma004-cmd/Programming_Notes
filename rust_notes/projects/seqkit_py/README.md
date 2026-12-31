# seqkit_py

A Python module written in Rust with **PyO3**, used in notebook 09. Python code imports it as `seqkit`.

| Rust item | In Python |
| --- | --- |
| `#[pyfunction] gc_content` | `seqkit.gc_content("ATGC")`, raises `ValueError` on an empty string |
| `#[pyfunction] kmer_counts` | `seqkit.kmer_counts("ATATGC", 2)` returns a `dict` |
| `#[pyfunction] gc_many` | `seqkit.gc_many([...])` releases the GIL while it works |
| `#[pyclass] ReadFilter` | `f = seqkit.ReadFilter(5); f.accept("ACGT"); f.kept` |

## Build and use it

```bash
python -m venv .venv && source .venv/bin/activate
pip install maturin
maturin develop --release        # compiles the Rust code and installs `seqkit` into the venv
python python_demo/demo.py
```

```text
0.6666666666666666
[('AT', 2), ('GC', 1), ('TA', 1), ('TG', 1)]
[1.0, 0.0, 0.5]
ACGTACGT True
ACG False
ACGTNACGT False
GGGGGG True
ReadFilter(min_length=5, kept=2, dropped=2)
ValueError: empty sequence
```

`maturin build --release` makes a wheel (`.whl`) you can share or publish to PyPI.
