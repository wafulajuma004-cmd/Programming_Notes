//! `seqkit`: sequence helpers written in Rust, imported from Python.
//!
//! Build and install into the active Python environment with `maturin develop --release`,
//! then `import seqkit` in Python.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use std::collections::HashMap;

/// GC fraction of a DNA sequence. Raises ValueError for an empty sequence.
#[pyfunction]
fn gc_content(seq: &str) -> PyResult<f64> {
    if seq.is_empty() {
        return Err(PyValueError::new_err("empty sequence"));
    }
    let gc = seq.bytes().filter(|b| matches!(b, b'G' | b'C' | b'g' | b'c')).count();
    Ok(gc as f64 / seq.len() as f64)
}

/// Counts every k-mer in a sequence. Returns a Python dict.
#[pyfunction]
fn kmer_counts(seq: &str, k: usize) -> PyResult<HashMap<String, usize>> {
    if k == 0 || k > seq.len() {
        return Err(PyValueError::new_err(format!("k must be between 1 and {}", seq.len())));
    }
    let mut counts = HashMap::new();
    for i in 0..=seq.len() - k {
        *counts.entry(seq[i..i + k].to_string()).or_insert(0) += 1;
    }
    Ok(counts)
}

/// GC fraction of many sequences at once. Releases the GIL while it works,
/// so other Python threads keep running.
#[pyfunction]
fn gc_many(py: Python<'_>, seqs: Vec<String>) -> Vec<f64> {
    py.detach(|| {
        seqs.iter()
            .map(|s| {
                let gc = s.bytes().filter(|b| matches!(b, b'G' | b'C')).count();
                gc as f64 / s.len().max(1) as f64
            })
            .collect()
    })
}

/// A Python class backed by a Rust struct.
#[pyclass]
struct ReadFilter {
    #[pyo3(get)]
    min_length: usize,
    #[pyo3(get)]
    kept: usize,
    #[pyo3(get)]
    dropped: usize,
}

#[pymethods]
impl ReadFilter {
    #[new]
    fn new(min_length: usize) -> Self {
        ReadFilter { min_length, kept: 0, dropped: 0 }
    }

    /// True if the read is long enough and has no N.
    fn accept(&mut self, read: &str) -> bool {
        let ok = read.len() >= self.min_length && !read.contains('N');
        if ok { self.kept += 1 } else { self.dropped += 1 }
        ok
    }

    fn __repr__(&self) -> String {
        format!("ReadFilter(min_length={}, kept={}, dropped={})", self.min_length, self.kept, self.dropped)
    }
}

/// The module definition: the name must match `lib.name` in Cargo.toml.
#[pymodule]
fn seqkit(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(gc_content, m)?)?;
    m.add_function(wrap_pyfunction!(kmer_counts, m)?)?;
    m.add_function(wrap_pyfunction!(gc_many, m)?)?;
    m.add_class::<ReadFilter>()?;
    Ok(())
}
